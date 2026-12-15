import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A `<list>` of components with no typed list (D-B of PR 69): objects such
 * as `<atom>`s and `<line>`s, or content such as `<p>`s and groups kept whole
 * as records (LISTS-2.5). It stays a `<list>`, a collection (LISTS-1.8,
 * LISTS-1.3, LISTS-2.3, LISTS-2.5), shown with commas between objects and one
 * item after another for content (LISTS-1.8). Also LISTS-1.8's two hints,
 * for a list of maths written as text.
 */
describe("list of objects or content tests @group3", async () => {
    /** The core, the text of each named component, and the diagnostics. */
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
        const diagnostics = getDiagnosticsByType(core);
        return { core, resolvePathToNodeIdx, component, textOf, diagnostics };
    }

    /** The codes of the diagnostics `records`. */
    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    it(
        "a list of atoms is a collection: an index picks an item, numItems counts them",
        { tags: principle("LISTS-1.3", "LISTS-2.3") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <p name="p"><list name="l"><atom symbol="H"/><atom symbol="He"/><atom symbol="Li"/></list></p>
    <p name="p2">$l[2].name $l.numItems</p>
    <p name="p3">$l[3]</p>
    `);
            expect((await component("l")).componentType).eq("list");
            // objects are inline: commas between them
            expect(await textOf("p")).eq("H, He, Li");
            expect(await textOf("p2")).eq("Helium 3");
            expect(await textOf("p3")).eq("Li");
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it("commas and blanks between the items are only separators", async () => {
        const { textOf, component, diagnostics } = await load(`
    <p name="p"><list name="l"><atom symbol="H"/>, <atom symbol="He"/>,
      <atom symbol="O"/></list></p>
    `);
        expect(await textOf("p")).eq("H, He, O");
        expect((await component("l")).stateValues.numItems).eq(3);
        expect(diagnostics.errors).eqls([]);
    });

    it(
        "a list of other objects, each kept whole",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { component, diagnostics } = await load(`
    <graph><list name="l"><line through="(0,0) (1,1)"/><line through="(0,1) (1,2)"/></list></graph>
    <p name="p">$l.numItems</p>
    <p name="p2">$l[2].slope</p>
    `);
            expect((await component("l")).componentType).eq("list");
            expect((await component("p")).stateValues.text).eq("2");
            expect((await component("p2")).stateValues.text).eq("1");
            expect(diagnostics.errors).eqls([]);
        },
    );

    it(
        "a list of content shows its items one after another",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <section><list name="l"><p name="a">one</p><p>two</p></list></section>
    <p name="p">$l.numItems</p>
    <p name="p2">$l[2].text</p>
    <list name="g"><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list>
    <p name="p3">$g</p>
    <p name="p4">$g.numItems</p>
    `);
            expect((await component("l")).stateValues.asList).eq(false);
            expect(await textOf("p")).eq("2");
            expect(await textOf("p2")).eq("two");
            // a group of several is one item, content: no commas between
            // groups
            expect((await component("g")).stateValues.asList).eq(false);
            expect(await textOf("p3")).eq("1234");
            expect(await textOf("p4")).eq("2");
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "a list in it, and a reference to one, are flattened into its items",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l"><atom symbol="H"/><list><atom symbol="He"/><atom symbol="O"/></list></list></p>
    <p name="p2">$l.numItems $l[3].name</p>
    <list name="l2"><atom symbol="C"/></list>
    <p name="p3"><list name="l3">$l2 <atom symbol="N"/></list> $l3.numItems</p>
    `);
            expect(await textOf("p")).eq("H, He, O");
            expect(await textOf("p2")).eq("3 Oxygen");
            expect(await textOf("p3")).eq("C, N 2");
            expect(diagnostics.errors).eqls([]);
        },
    );

    it(
        "a sort or shuffle flattens it",
        { tags: principle("LISTS-2.3", "LISTS-2.5") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <list name="l"><atom symbol="H"/><atom symbol="C"/><atom symbol="He"/></list>
    <p name="p"><sort sortByProp="atomicNumber">$l</sort></p>
    <p name="p2"><shuffle name="sh">$l</shuffle> $sh.numItems</p>
    <list name="c"><p>two</p><p>one</p></list>
    <sort name="so" sortByProp="text">$c</sort>
    <p name="p3">$so[1].text $so.numItems</p>
    `);
            expect(await textOf("p")).eq("H, He, C");
            expect((await textOf("p2")).endsWith(" 3")).eq(true);
            expect(await textOf("p3")).eq("one 2");
            expect(diagnostics.errors).eqls([]);
        },
    );

    it("an item picked by an index is of the list's type, in a list or an extend", async () => {
        const { component, textOf, diagnostics } = await load(`
    <p name="p"><list name="l">$a[2] $a[1]</list> $l.numItems $l[1].name</p>
    <p name="p2"><list name="l2" extend="$a[2]"/> $l2.numItems $l2[1].name</p>
    <list name="a"><atom symbol="H"/><atom symbol="C"/></list>
    <list name="c"><p>one</p><p>two</p></list>
    <list name="l3">$c[2] $c[1]</list>
    <p name="p3">$l3.numItems $l3[1].text</p>
    `);
        // objects and content, not read as maths
        expect((await component("l")).componentType).eq("list");
        expect((await component("l2")).componentType).eq("list");
        expect((await component("l3")).componentType).eq("list");
        expect(await textOf("p")).eq("C, H 2 Carbon");
        expect(await textOf("p2")).eq("C 1 Carbon");
        expect(await textOf("p3")).eq("2 two");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);

        // so text beside one is another type, and a sort of them with
        // nothing to compare is an error at load
        const { diagnostics: mixed } = await load(`
    <list name="a"><atom symbol="H"/><atom symbol="C"/></list>
    <list>$a[2] 5</list>
    <sort>$a[2] $a[1]</sort>
    `);
        expect(codes(mixed.errors)).eqls(["doenet-e0076", "doenet-e0080"]);
    });

    it("an iteration of a repeat, or a name in one, is of the type its template holds", async () => {
        const { component, textOf, diagnostics } = await load(`
    <repeatForSequence name="r" length="2" valueName="v"><atom name="a" atomicNumber="$v"/><number name="k">$v</number></repeatForSequence>
    <repeat name="r2" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat>
    <p name="p"><list name="l">$r[2].a $r[1].a</list> $l.numItems $l[1].name</p>
    <p name="p2"><list name="l2">$r2[2] $r2[1]</list> $l2[1].name</p>
    <p name="p3"><list name="l3" extend="$r[2].a"/> $l3[1].name</p>
    <p name="p4"><list name="l4">$r[1].k $r[2].k</list></p>
    <repeat name="r3" for="(1,2) (3,4)" valueName="v"><point name="P">$v</point></repeat>
    <graph><list name="l5">$r3[2].P $r3[1].P</list></graph>
    `);
        // objects, not read as maths
        expect((await component("l")).componentType).eq("list");
        expect((await component("l2")).componentType).eq("list");
        expect((await component("l3")).componentType).eq("list");
        expect(await textOf("p")).eq("He, H 2 Helium");
        expect(await textOf("p2")).eq("He, H Helium");
        expect(await textOf("p3")).eq("He Helium");
        // values of the type the template holds
        expect((await component("l4")).componentType).eq("numberList");
        expect(await textOf("p4")).eq("1, 2");
        expect((await component("l5")).componentType).eq("pointList");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an item a select, sort, shuffle or collect picks by an index is of the type of its items", async () => {
        const { component, textOf, diagnostics } = await load(`
    <select name="sel" numToSelect="2"><option><atom symbol="H"/></option><option><atom symbol="C"/></option></select>
    <sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort>
    <group name="g"><atom symbol="O"/><atom symbol="N"/></group>
    <collect name="c" componentType="atom" from="$g"/>
    <shuffle name="sh"><point>(1,2)</point><point>(3,4)</point></shuffle>
    <select name="mixed" numToSelect="2"><option><atom symbol="H"/></option><option><math>5</math></option></select>
    <p name="p"><list name="l">$sel[1] $sel[2]</list> $l[1].name</p>
    <p name="p2"><list name="l2">$so[1]</list> $l2[1].name</p>
    <p name="p3"><list name="l3">$c[2] $c[1]</list> $l3[1].name</p>
    <graph><list name="l4">$sh[1] $sh[2]</list></graph>
    <list name="l5">$mixed[1]</list>
    `);
        expect((await component("l")).componentType).eq("list");
        expect((await component("l2")).componentType).eq("list");
        expect((await component("l3")).componentType).eq("list");
        expect(await textOf("p2")).eq("N Nitrogen");
        expect(await textOf("p3")).eq("N, O Nitrogen");
        expect((await component("l4")).componentType).eq("pointList");
        // items of several types: not known at load, so a list of maths,
        // as before, with a warning naming the reference
        expect((await component("l5")).componentType).eq("mathList");
        expect(diagnostics.errors).eqls([]);
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0213"]);
        expect(diagnostics.warnings[0].message).contains("`$mixed[1]`");
    });

    it("an item whose type the load can't read makes a list of maths, with a warning naming it", async () => {
        const { component, diagnostics } = await load(`
    <repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
    <list name="l">1, $r[1].inner[1].a</list>
    `);
        // the fallback is unchanged: a list of maths
        expect((await component("l")).componentType).eq("mathList");
        expect(diagnostics.errors).eqls([]);
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0213"]);
        const [warning] = diagnostics.warnings;
        expect(warning.message).eq(
            'The type of `$r[1].inner[1].a` can\'t be read when the document loads, so this `<list>`, which has no `type`, is read as a list of maths. If its items are values, write `type` to say which, such as `<list type="text">`.',
        );
        // at the reference, not at the `<list>`
        expect(warning.position?.start.line).eq(3);
        expect(warning.position?.start.column).eq(23);
    });

    it("no warning when the type of every item is read at load", async () => {
        const { component, diagnostics } = await load(`
    <list name="a"><atom symbol="H"/><atom symbol="C"/></list>
    <repeatForSequence name="r" length="2" valueName="v"><atom name="a" atomicNumber="$v"/></repeatForSequence>
    <point name="P">(1,2)</point>
    <polygon name="poly" vertices="(0,0) (1,0) (0,1)"/>
    <sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort>
    <list name="l1">$a[2]</list>
    <list name="l2">$r[2].a</list>
    <list name="l3">$P.xs</list>
    <graph><list name="l4">$poly.vertices</list></graph>
    <list name="l5">1, 2, x</list>
    <list name="l6">$so[1]</list>
    <list name="l7"><math>x</math><number>2</number></list>
    <list name="l8"/>
    <function name="f">x^2</function>
    <list name="l9">$$f(2) 3</list>
    `);
        expect((await component("l1")).componentType).eq("list");
        expect((await component("l2")).componentType).eq("list");
        expect((await component("l3")).componentType).eq("mathList");
        expect((await component("l4")).componentType).eq("pointList");
        expect((await component("l5")).componentType).eq("mathList");
        expect((await component("l6")).componentType).eq("list");
        expect((await component("l7")).componentType).eq("mathList");
        expect((await component("l8")).componentType).eq("mathList");
        // a function call is an `<evaluate>`, whose value is a math
        expect((await component("l9")).componentType).eq("mathList");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a repeat over it, and an extend or a copy of it", async () => {
        const { textOf, diagnostics } = await load(`
    <list name="l"><atom symbol="H"/><atom symbol="C"/></list>
    <p name="p"><repeat for="$l" valueName="v">$v.name</repeat></p>
    <p name="p2"><list extend="$l" name="l2"><atom symbol="O"/></list> $l2.numItems $l2[3].name</p>
    <p name="p3"><list copy="$l" name="l3"/> $l3.numItems</p>
    `);
        expect(await textOf("p")).eq("Hydrogen, Carbon");
        expect(await textOf("p2")).eq("H, C, O 3 Oxygen");
        expect(await textOf("p3")).eq("H, C 2");
        expect(diagnostics.errors).eqls([]);
    });

    it(
        "a property or a name after it is its own (LISTS-2.3)",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l" hide><atom symbol="H" name="h"/><atom symbol="He"/></list>$l.hide</p>
    <p name="p2">$l.atomicNumber</p>
    `);
            expect(await textOf("p")).eq("true");
            // names nothing, an error after a `<list>` (DIAGNOSTICS-2.7, D-E of PR 69)
            expect(await textOf("p2")).eq("＿");
            expect(codes(diagnostics.errors)).eqls(["doenet-w0200"]);
            expect(diagnostics.errors[0].message).contains(
                "`$l[1].atomicNumber`",
            );
        },
    );

    it("objects beside values, content beside values, two objects and text beside objects are e0076", async () => {
        for (const content of [
            `<atom symbol="H"/><math>x</math>`,
            `<p>a</p><math>x</math>`,
            `<line/><circle/>`,
            `<atom symbol="H"/> He`,
            `<atom symbol="H"/><list>1 2</list>`,
        ]) {
            const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l">${content}</list></p>
    `);
            expect(await textOf("p"), content).eq("");
            expect(codes(diagnostics.errors), content).eqls(["doenet-e0076"]);
        }
        const { diagnostics } = await load(`
    <list name="l"><atom symbol="H"/> He</list>
    `);
        expect(diagnostics.errors[0].message).contains(
            "a `<atom>` and `He` (read as a `<text>`)",
        );
    });

    it("type naming a type of list beside objects is e0076", async () => {
        // a `<number>` can't read an atom (LISTS-2.8)
        const { diagnostics } = await load(`
    <list name="l" type="number"><atom symbol="H"/></list>
    `);
        expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);

        // a `<text>` reads an atom as its name, so a list of texts does
        const { textOf, diagnostics: diagnostics2 } = await load(`
    <p name="p"><list name="l" type="text"><atom symbol="H"/></list></p>
    `);
        expect(await textOf("p")).eq("Hydrogen");
        expect(codes(diagnostics2.errors)).eqls([]);
    });

    it(
        "an attribute of a typed list on a list of objects is e0004",
        { tags: principle("DIAGNOSTICS-2.8") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l" displayDigits="3"><atom symbol="H"/></list></p>
    <p name="p2"><list name="l2" asList="false"><atom symbol="H"/><atom symbol="C"/></list></p>
    `);
            // made as if it weren't written (DIAGNOSTICS-2.8)
            expect(await textOf("p")).eq("H");
            expect(codes(diagnostics.errors)).eqls(["doenet-e0004"]);
            expect(await textOf("p2")).eq("HC");
        },
    );

    it("a list of maths whose pieces are runs of letters suggests type text", async () => {
        const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l">red, green, blue</list></p>
    `);
        expect(await textOf("p")).eq("r e d, g r e e n, b l u e");
        expect(codes(diagnostics.infos)).eqls(["doenet-i0062"]);
        expect(diagnostics.infos[0].message).contains("`red`");
        expect(diagnostics.infos[0].message).contains(`type="text"`);

        for (const doenetML of [
            `<list>x, y, z</list>`,
            `<list>pi, alpha</list>`,
            `<list>red, x+1</list>`,
            `<list type="text">red, green</list>`,
            `<list type="math">red, green</list>`,
            `<list splitSymbols="false">red, green</list>`,
            // not known at load: `$b` is false, so `red` is one symbol
            `<boolean name="b">false</boolean><list splitSymbols="$b">red, green</list>`,
            `<mathList>red, green</mathList>`,
        ]) {
            const { diagnostics } = await load(doenetML);
            expect(codes(diagnostics.infos), doenetML).eqls([]);
        }
    });

    it(
        "a list of maths of tuples in a graph suggests type point",
        { tags: principle("TYPES-2.1") },
        async () => {
            const { component, diagnostics } = await load(`
    <graph><list name="l">(1,2) (3,4)</list></graph>
    `);
            // where it sits never changes its type (TYPES-2.1)
            expect((await component("l")).componentType).eq("mathList");
            expect(codes(diagnostics.infos)).eqls(["doenet-i0063"]);
            expect(diagnostics.infos[0].message).contains(`type="point"`);

            for (const doenetML of [
                `<p><list>(1,2) (3,4)</list></p>`,
                `<graph><list type="point">(1,2) (3,4)</list></graph>`,
                `<graph><list>(1,2) 3</list></graph>`,
            ]) {
                const { diagnostics } = await load(doenetML);
                expect(codes(diagnostics.infos), doenetML).eqls([]);
            }
        },
    );

    it("a typed list of values is unchanged: commas between its entries", async () => {
        const { component, textOf } = await load(`
    <p name="p"><list name="l"><math>x</math><math>y</math></list></p>
    `);
        expect((await component("l")).componentType).eq("mathList");
        expect(await textOf("p")).eq("x, y");
    });
});
