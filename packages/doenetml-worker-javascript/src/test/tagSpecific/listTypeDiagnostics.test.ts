import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The diagnostics of a `<list>` with no `type` whose type is decided at load
 * (`listTypesAtLoad.ts`): the warning that an item's type can't be read
 * (`doenet-w0213`) only where the load can't read it, inputs read with their
 * value types, an empty list adding no type (COLL-4), and one diagnostic for
 * one cause (DIAG).
 */
describe("list type diagnostics @group3", async () => {
    /** The core, the text and type of each named component, and the diagnostics. */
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
        return { component, textOf, typeOf, diagnostics };
    }

    /** The codes of the diagnostics `records`. */
    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    const UNREAD = "doenet-w0213";

    it("a list reading its own entry gives no w0213, and is typed by its other items", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <p name="p1"><list name="l">3 $l[1]</list></p>
    <p name="p2"><list name="t"><text>a</text> $t[1]</list></p>
    <p name="p3"><list name="n">3 <list name="inner">$n[1]</list></list></p>
    `);
        expect(await textOf("p1")).eq("3, 3");
        expect(await typeOf("l")).eq("mathList");
        expect(await textOf("p2")).eq("a, a");
        expect(await typeOf("t")).eq("textList");
        expect(await textOf("p3")).eq("3, 3");
        expect(await typeOf("n")).eq("mathList");
        expect(await typeOf("inner")).eq("mathList");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("two lists reading each other's entries give no w0213, and take the type their items decide", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <p name="p1"><list name="l">3 $k[1]</list></p>
    <p name="p2"><list name="k">5 $l[1]</list></p>
    <p name="p3"><list name="a"><text>x</text> $b[1]</list></p>
    <p name="p4"><list name="m">$b[1]</list></p>
    <p name="p5"><list name="b">$a[1] y</list></p>
    `);
        // maths, from their text
        expect(await textOf("p1")).eq("3, 5");
        expect(await textOf("p2")).eq("5, 3");
        expect(await typeOf("l")).eq("mathList");
        expect(await typeOf("k")).eq("mathList");
        // `b` is typed by `a`'s text, and `m` by `b`, though `m` is
        // decided while `b` waits for `a`
        expect(await typeOf("a")).eq("textList");
        expect(await typeOf("b")).eq("textList");
        expect(await typeOf("m")).eq("textList");
        expect(await textOf("p3")).eq("x, x");
        expect(await textOf("p4")).eq("x");
        expect(await textOf("p5")).eq("x, y");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a reference the load can't read beside a list's own entry still gives w0213", async () => {
        const { typeOf, diagnostics } = await load(`
    <repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
    <list name="l">3 $l[1] $r[1].inner[1].a</list>
    `);
        expect(await typeOf("l")).eq("mathList");
        expect(diagnostics.errors).eqls([]);
        expect(codes(diagnostics.warnings)).eqls([UNREAD]);
        expect(diagnostics.warnings[0].message).contains("`$r[1].inner[1].a`");
    });

    it("lists of two types reading each other are still e0076", async () => {
        const { textOf, diagnostics } = await load(`
    <p name="p1"><list name="l"><text>a</text> $k[1]</list></p>
    <p name="p2"><list name="k"><math>1</math> $l[1]</list></p>
    `);
        expect(await textOf("p1")).eq("");
        expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a property that doesn't exist gives only its own diagnostic", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <math name="x">1</math>
    <p name="p"><list name="l">$x.nothere 2</list></p>
    <p name="pm"><mathList>$x.nothere 2</mathList></p>
    `);
        expect(await textOf("p")).eq("＿, 2");
        expect(await typeOf("l")).eq("mathList");
        // the same as for `<mathList>`: the reference's own warning, once
        // each
        expect(codes(diagnostics.warnings)).eqls([
            "doenet-w0104",
            "doenet-w0104",
        ]);
    });

    it("a slider or choiceInput in a list is read with its value type", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <slider name="s"/>
    <choiceInput name="ci" preselectChoice="1"><choice>red</choice><choice>green</choice></choiceInput>
    <choiceInput name="cm" preselectChoice="2"><choice><math>x</math></choice><choice><math>y</math></choice></choiceInput>
    <choiceInput name="ce" extend="$ci"/>
    <slider name="st" type="text"><text>a</text><text>b</text></slider>
    <p name="p1"><list name="l1">$s 3</list></p>
    <p name="p2"><list name="l2">$ci</list></p>
    <p name="p3"><list name="l3">$ci blue</list></p>
    <p name="p4"><list name="l4">$cm 3</list></p>
    <p name="p5"><list name="l5">$ce</list></p>
    <p name="p6"><list name="l6">$st</list></p>
    <p name="p7"><list name="l7">$ci <math>2</math></list></p>
    <slider name="s2" extend="$s"/>
    <p name="p8"><list name="l8">$s2 3</list></p>
    `);
        // a slider's value is a number, so with text beside it, numbers
        expect(await typeOf("l1")).eq("numberList");
        expect(await textOf("p1")).eq("0, 3");
        // text choices give a text list: `red`, not `r e d`
        expect(await typeOf("l2")).eq("textList");
        expect(await textOf("p2")).eq("red");
        expect(await typeOf("l3")).eq("textList");
        expect(await textOf("p3")).eq("red, blue");
        expect(await typeOf("l4")).eq("mathList");
        expect(await textOf("p4")).eq("y, 3");
        expect(await typeOf("l5")).eq("textList");
        expect(await typeOf("l6")).eq("textList");
        expect(await textOf("p6")).eq("a");
        // a slider made with `extend` is read as the slider it copies
        expect(await typeOf("l8")).eq("numberList");
        expect(await textOf("p8")).eq("0, 3");
        // a text choice input beside a math is a mix of types
        expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a slider or choiceInput written in a list is read with its value's kind, with no w0213", async () => {
        const { typeOf, diagnostics } = await load(`
    <list name="l1"><slider/> <text>q</text></list>
    <list name="l2"><choiceInput><choice>red</choice></choiceInput></list>
    `);
        expect(await typeOf("l1")).eq("_error");
        expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
        // named by the tag written
        expect(diagnostics.errors[0].message).contain(
            "a `<slider>` and a `<text>`",
        );
        expect(await typeOf("l2")).eq("textList");
        // (the typed list then leaves out the input it can't hold, as before)
        expect(codes(diagnostics.warnings)).not.contain(UNREAD);
    });

    it("a choiceInput whose choices hold an entry of a list is read once that list is typed", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <p name="p"><list name="l">$ci</list></p>
    <choiceInput name="ci" preselectChoice="1"><choice><math>$m[1]</math></choice></choiceInput>
    <list name="m">1 2</list>
    `);
        expect(await typeOf("l")).eq("mathList");
        expect(await textOf("p")).eq("1");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an empty list with no type adds no items, so no type", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <p name="p1"><list name="a"><atom symbol="C"/><atom symbol="O"/></list><list name="e"/></p>
    <p name="p2"><list name="l2">$a $e</list></p>
    <list name="t" type="text">x y</list>
    <p name="p3"><list name="l3">$t $e</list></p>
    <list name="ee"><list/> <list> </list></list>
    <p name="p4"><list name="l4"><atom symbol="N"/> $ee</list></p>
    <p name="p5"><list name="l5"><atom symbol="N"/><list/></list></p>
    <p name="p6"><sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><list/><atom symbol="C"/></sort></p>
    <p name="p7">$e.numItems $l2.numItems</p>
    `);
        // on its own, a list of maths
        expect(await typeOf("e")).eq("mathList");
        expect(await typeOf("ee")).eq("mathList");
        expect(await typeOf("l2")).eq("list");
        expect(await textOf("p2")).eq("C, O");
        expect(await typeOf("l3")).eq("textList");
        expect(await textOf("p3")).eq("x, y");
        expect(await typeOf("l4")).eq("list");
        expect(await typeOf("l5")).eq("list");
        expect(await textOf("p6")).eq("C, O");
        expect(await textOf("p7")).eq("0 2");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a list that may have items adds its type, so a mix of kinds is still e0076", async () => {
        const { diagnostics } = await load(`
    <number name="n">0</number>
    <list name="e"><sequence length="$n"/></list>
    <list name="m"><math>1</math></list>
    <mathList name="ml">$nothing</mathList>
    <list name="l1"><atom symbol="C"/> $e</list>
    <list name="l2"><atom symbol="C"/> $m</list>
    <list name="l3"><atom symbol="C"/> <math>1</math></list>
    <list name="l4"><atom symbol="C"/> $ml</list>
    `);
        expect(codes(diagnostics.errors)).eqls(Array(4).fill("doenet-e0076"));
        // a reference that names nothing is a blank entry, not nothing
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0104"]);
    });

    it("an empty list that says its type adds no items, and gives its type only where nothing else does", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <textList name="tl"/>
    <list name="t" type="math"/>
    <mathList name="ml"/>
    <p name="p1"><list name="l1"><atom symbol="C"/> $t</list></p>
    <p name="p2"><list name="l2"><atom symbol="C"/> $ml <numberList/></list></p>
    <p name="p3"><sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><textList/><atom symbol="C"/></sort></p>
    <p name="p4"><list name="l4" type="math">$tl 1</list></p>
    <p name="p5"><list name="l5">$tl</list></p>
    <p name="p6"><list name="l6">a b $tl</list></p>
    <p name="p7"><list name="l7"><list name="inner">$tl</list> <atom symbol="N"/></list></p>
    <repeat name="r" for="$tl" valueName="v"><text>$v</text></repeat>
    `);
        expect(await typeOf("l1")).eq("list");
        expect(await textOf("p1")).eq("C");
        expect(await typeOf("l2")).eq("list");
        expect(await textOf("p3")).eq("C, O");
        expect(await typeOf("l4")).eq("mathList");
        expect(await textOf("p4")).eq("1");
        // alone, or beside text, a list of the type it says
        expect(await typeOf("l5")).eq("textList");
        expect(await typeOf("l6")).eq("textList");
        expect(await textOf("p6")).eq("a, b");
        expect(await typeOf("inner")).eq("textList");
        expect(await typeOf("l7")).eq("list");
        expect(await textOf("p7")).eq("N");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("empty lists of number and math, in either order, make a list of maths", async () => {
        const { typeOf, diagnostics } = await load(`
    <numberList name="nl"/>
    <mathList name="ml"/>
    <list name="l1">$nl $ml</list>
    <list name="l2">$ml $nl</list>
    <list name="l3">$nl <numberList/></list>
    `);
        expect(await typeOf("l1")).eq("mathList");
        expect(await typeOf("l2")).eq("mathList");
        expect(await typeOf("l3")).eq("numberList");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a slider made with extend beside a text is a mix of a number and a text", async () => {
        const { typeOf, diagnostics } = await load(`
    <slider name="s"/>
    <slider name="s2" extend="$s"/>
    <list name="l">$s2 <text>q</text></list>
    `);
        expect(await typeOf("l")).eq("_error");
        expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
        expect(diagnostics.errors[0].message).contain(
            "a `<number>` and a `<text>`",
        );
        expect(diagnostics.warnings).eqls([]);
    });

    it("an empty list that says its type, standing for a value, is still of its type", async () => {
        const { textOf, diagnostics } = await load(`
    <booleanList name="bl"/>
    <numberList name="nl"/>
    <p name="p1"><math name="m">$bl + 1</math></p>
    <boolean name="b">$nl</boolean>
    <boolean name="b2"><numberList/></boolean>
    `);
        expect(await textOf("p1")).eq("＿ + 1");
        expect(codes(diagnostics.warnings)).eqls(Array(3).fill("doenet-w0203"));
        expect(diagnostics.errors).eqls([]);
    });

    it("a name the branches declare with different tags gives only e0094", async () => {
        const branches = `
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent>
    <select name="s"><option><math name="y">1</math></option><option><text name="y">a</text></option></select>
    <conditionalContent name="c3"><case condition="$b"><repeat name="w" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="w" numToSelect="2"><option><text>c</text></option><option><text>d</text></option></select></else></conditionalContent>
    `;
        for (const list of [
            `<list>$cc.x</list>`,
            `<list>$cc.x <math>2</math></list>`,
            `<list type="math">$cc.x</list>`,
            `<list type="text">$cc.x</list>`,
            `<list><list>$cc.x</list> 2</list>`,
            `<list>$s.y</list>`,
            // the tag, as the bare form (D74 item 4)
            `<list extend="$cc.x"/>`,
            `<list copy="$cc.x"/>`,
            `<list extend="$s.y"/>`,
            // collections of different tags whose items differ too
            `<list>$c3.w</list>`,
            `<list extend="$c3.w"/>`,
        ]) {
            const { diagnostics } = await load(
                `${branches}<p name="p">${list}</p>`,
            );
            expect(codes(diagnostics.errors), list).eqls(["doenet-e0094"]);
            expect(diagnostics.warnings, list).eqls([]);
        }
    });

    it("a name the branches declare as an empty list and a list of another type gives only e0094", async () => {
        // an empty list adds no items (COLL-4), but the name is still of
        // its type, so the list tag gets the bare form's error (D74 item 4)
        for (const [x1, x2] of [
            [`<textList name="x"/>`, `<mathList name="x">1</mathList>`],
            [`<textList name="x"/>`, `<mathList name="x"/>`],
            [
                `<textList name="x"/>`,
                `<repeat name="x" for="1 2" valueName="v">$v</repeat>`,
            ],
            [`<list name="x"/>`, `<textList name="x">a</textList>`],
        ]) {
            for (const list of [
                `<list>$cc.x</list>`,
                `<list extend="$cc.x"/>`,
            ]) {
                const { diagnostics } = await load(`
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b">${x1}</case><else>${x2}</else></conditionalContent>
    <p name="p">${list}</p>
    `);
                expect(codes(diagnostics.errors), x1 + x2 + list).eqls([
                    "doenet-e0094",
                ]);
                expect(diagnostics.warnings, x1 + x2 + list).eqls([]);
            }
        }
    });

    it("collections of one type in the branches still make a list of that type", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>4</math></option></select></else></conditionalContent>
    <p name="p"><list name="l">$cc.x</list></p>
    `);
        expect(await typeOf("l")).eq("mathList");
        expect((await textOf("p")).split(", ").sort()).eqls(["3", "4"]);
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a sort or shuffle names a reference to a slider, or to a copied input, by its value's type", async () => {
        const { diagnostics } = await load(`
    <slider name="s"/>
    <mathInput name="m" prefill="x"/>
    <mathInput name="m2" extend="$m"/>
    <sort><text>z</text>$s</sort>
    <shuffle><text>z</text>$s</shuffle>
    <sort><text>z</text>$m2</sort>
    `);
        expect(codes(diagnostics.errors)).eqls(Array(3).fill("doenet-e0076"));
        const messages = diagnostics.errors.map(({ message }) => message);
        expect(messages[0]).contain("a `<text>` and a `<number>`");
        expect(messages[1]).contain("a `<text>` and a `<number>`");
        expect(messages[2]).contain("a `<text>` and a `<math>`");
        expect(diagnostics.warnings).eqls([]);
    });

    it("an empty list adds no items to a tally, a shuffle or a repeat's for", async () => {
        const { component, textOf, typeOf, diagnostics } = await load(`
    <tally name="t1"><textList/><number>3</number><number>3</number></tally>
    <tally name="t2"><list/><number>3</number></tally>
    <textList name="tl"/>
    <p name="p1"><repeat for="$tl 3" valueName="v"><text>[$v]</text></repeat></p>
    <p name="p2"><shuffle><atom symbol="C"/><list/><textList/></shuffle></p>
    <list name="t" type="text"/>
    <p name="p3"><list name="l3">$t</list></p>
    <p name="p4"><list name="l4"><atom symbol="C"/> $t <list type="text"/></list></p>
    `);
        expect((await component("t1")).stateValues.categories).eqls([3]);
        expect((await component("t2")).stateValues.categories).eqls([3]);
        expect(await textOf("p1")).eq("[3]");
        expect(await textOf("p2")).eq("C");
        expect(await typeOf("l3")).eq("textList");
        expect(await textOf("p4")).eq("C");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a repeat over empty lists, typed or not, with type written is of that type", async () => {
        const { diagnostics } = await load(`
    <textList name="tl"/>
    <mathList name="ml"/>
    <repeat for="$tl" type="math" valueName="v"><point extend="$v"/></repeat>
    <repeat for="$ml" type="text" valueName="w"><point extend="$w"/></repeat>
    <list name="e"/>
    <repeat for="$e" type="text" valueName="u"><point extend="$u"/></repeat>
    `);
        // `type` types every item (D44 decision 4): `$v` is a math, which
        // a point may be made from, and `$w` and `$u` texts, which it may
        // not, whether the empty list says a type or not
        expect(codes(diagnostics.errors)).eqls([
            "doenet-e0065",
            "doenet-e0065",
        ]);
        expect(diagnostics.errors[0].message).contain("`$w`");
        expect(diagnostics.errors[1].message).contain("`$u`");
        expect(diagnostics.warnings).eqls([]);
    });

    it("a repeat over a reference naming nothing is of no type, whatever type says", async () => {
        const { diagnostics } = await load(`
    <list name="e"/>
    <textList name="tl"/>
    <group name="g">$nothing</group>
    <repeat for="$nothing" type="text" valueName="v"><point extend="$v"/></repeat>
    <repeat for="$e $nothing" type="text" valueName="w"><point extend="$w"/></repeat>
    <repeat for="$tl $nothing" valueName="u"><point extend="$u"/></repeat>
    <repeat for="$g" type="text" valueName="x"><point extend="$x"/></repeat>
    `);
        // the repeat iterates over the blank `$nothing` gives, which is no
        // text, so only the reference's own warning
        expect(codes(diagnostics.errors)).eqls([]);
        expect(codes(diagnostics.warnings)).eqls([
            "doenet-w0104",
            "doenet-w0104",
            "doenet-w0104",
            "doenet-w0104",
        ]);
    });

    it("an empty list with no type, standing for a value, says no type", async () => {
        const { diagnostics } = await load(`
    <list name="e"/>
    <boolean><list/></boolean>
    <boolean>$e</boolean>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an index that names nothing gives only its own warning", async () => {
        const { typeOf, diagnostics } = await load(`
    <math name="x">1</math>
    <list name="l">$x[3] 2</list>
    `);
        expect(await typeOf("l")).eq("mathList");
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0100"]);
        expect(diagnostics.errors).eqls([]);
    });

    it("w0213 sits at the list tag made with extend, and names the items of a collect", async () => {
        const { diagnostics } = await load(`
    <repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
    <list name="w" extend="$r[1].inner[1].a"/>
    <group name="g"><math>1</math></group>
    <list name="l">  <collect from="$g"/></list>
    `);
        expect(codes(diagnostics.warnings)).eqls([UNREAD, UNREAD]);
        const [atTag, ofCollect] = diagnostics.warnings;
        expect(atTag.message).contain("`$r[1].inner[1].a`");
        expect(atTag.position?.start.line).eq(3);
        expect(atTag.position?.start.column).eq(5);
        expect(ofCollect.message).contain("the items of `<collect>`");
        expect(ofCollect.position?.start.line).eq(5);
        expect(ofCollect.position?.start.column).eq(22);
        expect(diagnostics.errors).eqls([]);
    });
});
