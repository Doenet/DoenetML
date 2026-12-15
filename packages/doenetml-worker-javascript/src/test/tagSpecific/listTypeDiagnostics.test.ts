import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** One cause, one diagnostic: a `<collect>` with no `componentType`. */
const DIAG4 = { tags: principle("DIAGNOSTICS-2.4") };

/**
 * The diagnostics of a `<list>` with no `type` whose type is decided at load
 * (`listTypesAtLoad.ts`): the warning that an item's type can't be read
 * (`doenet-w0213`) only where the load can't read it, references to inputs
 * read with their value types (an input written in a list is an error,
 * `doenet-e0100`), an empty list of its type (every list has a type), and
 * one diagnostic for one cause (DIAG).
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
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
            core,
            doenetML,
        );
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

    it(
        "a property that doesn't exist gives only its own diagnostic, an error (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.4",
                    "DIAGNOSTICS-2.5",
                ),
                "changed",
            ],
        },
        async () => {
            const { textOf, typeOf, diagnostics } = await load(`
    <math name="x">1</math>
    <p name="p"><list name="l">$x.nothere 2</list></p>
    <p name="pm"><mathList>$x.nothere 2</mathList></p>
    `);
            // a property a `<math>` doesn't have is the error at load (DIAGNOSTICS-2.7); a
            // list can't show an error in an entry, so the list is made with
            // a blank there, as before, and the error is shown after it
            // (DIAGNOSTICS-2.5). The same as for `<mathList>`: the reference's own
            // error, once each.
            expect(await textOf("p")).eq("＿, 2");
            expect(await textOf("pm")).eq("＿, 2");
            expect(await typeOf("l")).eq("mathList");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0106",
                "doenet-e0106",
            ]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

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

    it("an input written in a list, a typed list, a sort or a shuffle is an error, and nothing else", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <slider name="s"/>
    <p name="p1"><list name="l1"><slider/> <text>q</text></list></p>
    <p name="p2"><list name="l2"><choiceInput><choice>red</choice></choiceInput></list></p>
    <p name="p3"><list name="l3"><mathInput prefill="x"/> 3</list></p>
    <p name="p4"><list name="l4" type="text"><textInput/> a</list></p>
    <p name="p5"><mathList name="l5"><mathInput/> 3</mathList></p>
    <p name="p6"><numberList name="l6"><slider/> 3</numberList></p>
    <p name="p7"><sort name="so"><mathInput prefill="3"/> 1</sort></p>
    <p name="p8"><shuffle name="sh"><textInput/> <text>b</text></shuffle></p>
    <p name="p9"><list name="l9"><booleanInput/> <matrixInput/></list></p>
    <p name="p10"><list name="l10"><slider name="s2" extend="$s"/> 3</list></p>
    <p name="p11">$l3.numItems</p>
    `);
        const tags = [
            ["slider", "list"],
            ["choiceInput", "list"],
            ["mathInput", "list"],
            ["textInput", "list"],
            // a typed list tag is a `<list>`
            ["mathInput", "list"],
            ["slider", "list"],
            ["mathInput", "sort"],
            ["textInput", "shuffle"],
            ["booleanInput", "list"],
            ["matrixInput", "list"],
            // made with `extend`, still an input written there
            ["slider", "list"],
        ];
        expect(codes(diagnostics.errors)).eqls(
            Array(tags.length).fill("doenet-e0100"),
        );
        diagnostics.errors.forEach(({ message }, i) => {
            const [input, collection] = tags[i];
            expect(message).eq(
                `This \`<${input}>\` is an input, which is shown where it is written, but the \`<${collection}>\` it is written in doesn't show its children. Write the \`<${input}>\` outside the \`<${collection}>\` with a name, such as \`<${input} name="x"/>\`, and put \`$x\`, its value, in the \`<${collection}>\`.`,
            );
        });
        // placed at the input
        expect(diagnostics.errors[0].position?.start.line).eq(3);
        expect(diagnostics.errors[0].position?.start.column).eq(34);
        // one cause, one diagnostic: no w0213, e0076, or "Invalid
        // children" as the document runs
        expect(diagnostics.warnings).eqls([]);
        expect(diagnostics.infos).eqls([]);
        // the collection shows the error
        for (const name of ["l1", "l2", "l3", "l5", "l10"]) {
            expect(await typeOf(name), name).eq("_error");
        }
        expect(await textOf("p11")).eq("＿");
    });

    it("a repeat over a list holding an error shows the error, and the document still runs", async () => {
        const { textOf, diagnostics } = await load(`
    <list name="l1"><mathInput/> 3</list>
    <mathList name="l2"><mathInput/> 3</mathList>
    <list name="l3"><math>1, 2</math> 3</list>
    <p name="p1"><repeat for="$l1" valueName="v"><math>$v</math></repeat></p>
    <p name="p2"><repeat for="$l2" valueName="v"><math>$v</math></repeat></p>
    <p name="p3"><repeat for="$l3" valueName="v"><math>$v</math></repeat></p>
    <p name="p4"><repeatForSequence from="1" to="2" valueName="i"><math>$l1[$i]</math></repeatForSequence></p>
    <list name="l5"><bogus/> 3</list>
    <list name="l6"><math><bogus/></math> 3</list>
    <tally name="l7"><bogus/> 3 1</tally>
    <list name="l8"><group><bogus/></group> 3</list>
    <p name="p5"><repeat for="$l5" valueName="v"><math>$v</math></repeat></p>
    <p name="p6"><repeat for="$l6" valueName="v"><math>$v</math></repeat></p>
    <p name="p7"><repeat for="$l7" valueName="v"><math>$v</math></repeat></p>
    <p name="p8"><repeat for="$l8" valueName="v"><math>$v</math></repeat></p>
    `);
        // each list is its error, read as a blank, as `$l1` is: also of an
        // error of any kind, in a `<math>` there, or in a list operator
        expect(await textOf("p1")).eq("＿");
        expect(await textOf("p2")).eq("＿");
        expect(await textOf("p3")).eq("＿");
        expect(await textOf("p4")).eq("＿, ＿");
        expect(await textOf("p5")).eq("＿");
        expect(await textOf("p6")).eq("＿");
        expect(await textOf("p7")).eq("＿");
        // an error in a `<group>` is shown there, and the list is a list
        expect(await textOf("p8")).eq("3");
        expect(codes(diagnostics.errors).sort()).eqls([
            ...Array(4).fill("doenet-e0002"),
            "doenet-e0098",
            "doenet-e0100",
            "doenet-e0100",
        ]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("an input as the one component of a group or an iteration in a list is the same error", async () => {
        const { textOf, diagnostics } = await load(`
    <p name="p1"><list name="l1"><group><mathInput/></group> 3</list></p>
    <p name="p2"><list name="l2"><repeat for="1 2" valueName="v"><mathInput/></repeat></list></p>
    <p name="p3"><list name="l3"><conditionalContent><case condition="true"><textInput/></case></conditionalContent> <text>a</text></list></p>
    <p name="p4"><list name="l4"><list><slider/></list> <text>a</text></list></p>
    <p name="p5"><list name="l5"><group><textInput/><text>b</text></group> <group><math>1</math><text>a</text></group></list></p>
    `);
        expect(codes(diagnostics.errors)).eqls(Array(4).fill("doenet-e0100"));
        expect(diagnostics.warnings).eqls([]);
        expect(await textOf("p1")).eq("3");
        expect(await textOf("p3")).eq("a");
        // a group of several is content, which may hold an input
        expect(await textOf("p5")).eq("b1a");
    });

    it("an input referenced in a list, a sort or a repeat's for is its value", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <slider name="s"/>
    <slider name="s2" extend="$s"/>
    <mathInput name="mi" prefill="x"/>
    <p name="p1"><list name="l1">$s2 3</list></p>
    <p name="p2"><sort>$s 3 1</sort></p>
    <p name="p3"><repeat for="$s 3" valueName="v"><number>$v+1</number></repeat></p>
    <p name="p4"><list name="l4">$mi 3</list></p>
    <p name="p5"><mathList>$mi 3</mathList></p>
    `);
        expect(await typeOf("l1")).eq("numberList");
        expect(await textOf("p1")).eq("0, 3");
        expect(await textOf("p2")).eq("0, 1, 3");
        expect(await textOf("p3")).eq("1, 4");
        expect(await typeOf("l4")).eq("mathList");
        expect(await textOf("p4")).eq("x, 3");
        expect(await textOf("p5")).eq("x, 3");
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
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

    it("an empty list with no type is a list of maths, also beside other items", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <p name="p1"><list name="a"><atom symbol="C"/><atom symbol="O"/></list><list name="e"/></p>
    <p name="p2"><list name="l2">$a $e</list></p>
    <list name="t" type="text">x y</list>
    <p name="p3"><list name="l3">$t $e</list></p>
    <p name="p4"><list name="l4">$e <text>hi</text></list></p>
    <p name="p5"><list name="l5"><atom symbol="N"/><list/></list></p>
    <p name="p6"><sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><list/><atom symbol="C"/></sort></p>
    <p name="p7"><list name="l7">$e 1</list></p>
    <p name="p8">$e.numItems $l7.numItems</p>
    <p name="p9"><list name="l9"><atom symbol="N"/> <mathList/></list></p>
    <p name="p10"><sort name="so2" sortByProp="atomicNumber"><atom symbol="O"/><textList/><atom symbol="C"/></sort></p>
    `);
        expect(await typeOf("e")).eq("mathList");
        expect(await typeOf("l7")).eq("mathList");
        expect(await textOf("p7")).eq("1");
        expect(await textOf("p8")).eq("0 1");
        expect(codes(diagnostics.errors)).eqls(Array(6).fill("doenet-e0076"));
        expect(diagnostics.errors[0].message).contain(
            "a `<atom>` and a `<math>`",
        );
        expect(diagnostics.errors[1].message).contain(
            "a `<text>` and a `<math>`",
        );
        expect(diagnostics.errors[4].message).contain(
            "a `<atom>` and a `<math>`",
        );
        expect(diagnostics.errors[5].message).contain(
            "a `<atom>` and a `<text>`",
        );
        for (const name of ["l2", "l3", "l4", "l9"]) {
            expect(await typeOf(name), name).eq("_error");
        }
        // an empty `<list>` written in a list of atoms takes its kind, an
        // empty collection (LISTS-1.8, #2735)
        expect(await typeOf("l5")).eq("list");
        expect(diagnostics.warnings).eqls([]);
    });

    it("a list that may have items adds its type, so a mix of kinds is still e0076", async () => {
        const { diagnostics } = await load(`
    <number name="n">0</number>
    <list name="e"><sequence length="$n"/></list>
    <list name="m"><math>1</math></list>
    <number name="five">5</number>
    <mathList name="ml">$m[$five]</mathList>
    <list name="l1"><atom symbol="C"/> $e</list>
    <list name="l2"><atom symbol="C"/> $m</list>
    <list name="l3"><atom symbol="C"/> <math>1</math></list>
    <list name="l4"><atom symbol="C"/> $ml</list>
    `);
        expect(codes(diagnostics.errors)).eqls(Array(4).fill("doenet-e0076"));
        // an index past the end, from a value (DIAGNOSTICS-2.7), is a blank
        // entry, not nothing
        expect(diagnostics.warnings).eqls([]);
    });

    it("an empty list that says its type is of that type beside other items", async () => {
        const { textOf, typeOf, diagnostics } = await load(`
    <textList name="tl"/>
    <list name="t" type="math"/>
    <numberList name="nl"/>
    <pointList name="pl"/>
    <p name="p1"><list name="l1"><atom symbol="C"/> $t</list></p>
    <p name="p2"><list name="l2" type="math">$tl 1</list></p>
    <p name="p3"><list name="l3">$tl <boolean>true</boolean></list></p>
    <p name="p4"><list name="l4">$tl <point>(1,2)</point></list></p>
    <p name="p5"><list name="l5"><textList/> <point>(1,2)</point></list></p>
    <p name="p6"><list name="l6">$pl <text>a</text></list></p>
    <p name="p7"><list name="l7">$tl $nl</list></p>
    <p name="p8"><list name="l8">$tl</list></p>
    <p name="p9"><list name="l9">a b $tl</list></p>
    <repeat name="r" for="$tl" valueName="v"><text>$v</text></repeat>
    `);
        expect(codes(diagnostics.errors)).eqls(Array(6).fill("doenet-e0076"));
        for (const name of ["l1", "l3", "l4", "l5", "l6", "l7"]) {
            expect(await typeOf(name), name).eq("_error");
        }
        // not a blank, nor "Invalid children", as the document runs
        expect(diagnostics.warnings).eqls([]);
        // alone, or beside text, a list of the type it says
        expect(await typeOf("l8")).eq("textList");
        expect(await typeOf("l9")).eq("textList");
        expect(await textOf("p9")).eq("a, b");
        // with `type` written, a list of texts is read as maths (LISTS-2.8)
        expect(await typeOf("l2")).eq("mathList");
        expect(await textOf("p2")).eq("1");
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
            // the tag, as the bare form (CHOICES-1.5)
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

    it(
        "a name the branches declare as an empty list and a list of another type gives only e0094",
        { tags: principle("DIAGNOSTICS-2.7") },
        async () => {
            // an empty list adds no items (LISTS-2.5), but the name is still of
            // its type, so the list tag gets the bare form's error (CHOICES-1.5)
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
        },
    );

    it(
        "a reference that is its own error gives no w0213 beside it (DIAGNOSTICS-2.4)",
        DIAG4,
        async () => {
            const branches = `
    <booleanInput name="b"/>
    <repeat name="r" for="1" valueName="k"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></repeat>
    <section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></section>
    <section name="sec2" copy="$sec"/>
    <conditionalContent name="c2"><case condition="$b"><math name="x">1</math></case><else><text>a</text></else></conditionalContent>
    <textList name="t">a b</textList>
    <choiceInput name="ci"><choice>$t[1]</choice></choiceInput>
    `;
            for (const [list, code] of [
                // through an iteration or a copy: the every-branch rule's error
                [`<list>$r[1].cc.x</list>`, "doenet-e0094"],
                [`<list extend="$r[1].cc.x"/>`, "doenet-e0094"],
                [`<list>$sec2.cc.x</list>`, "doenet-e0094"],
                [`<list extend="$sec2.cc.x"/>`, "doenet-e0094"],
                // a name a branch lacks
                [`<list>$c2.x</list>`, "doenet-e0093"],
                // an input whose value type its choices don't decide
                [`<list>$ci</list>`, "doenet-e0091"],
            ]) {
                const { diagnostics } = await load(
                    `${branches}<p name="p">${list}</p>`,
                );
                expect(codes(diagnostics.errors), list).eqls([code]);
                expect(diagnostics.warnings, list).eqls([]);
            }
        },
    );

    it("a repeat's value in a list gives no w0213 when the repeat's for is the error", async () => {
        const { diagnostics } = await load(`
    <text name="t">a</text>
    <repeat for="1 $t" valueName="d"><list>$d.P</list></repeat>
    <list name="l">1 a</list>
    <repeat for="$l" type="text" valueName="e"><list>$e.P</list></repeat>
    `);
        expect(codes(diagnostics.errors)).eqls([
            "doenet-e0081",
            "doenet-e0081",
        ]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a list tag of a name the branches declare with different tags is e0094, as the bare form", async () => {
        const branches = `
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent>
    `;
        for (const list of [
            `<mathList extend="$cc.x"/>`,
            `<textList extend="$cc.x"/>`,
            `<mathList>$cc.x</mathList>`,
        ]) {
            const { diagnostics } = await load(
                `${branches}<p name="p">${list}</p>`,
            );
            expect(codes(diagnostics.errors), list).eqls(["doenet-e0094"]);
            expect(diagnostics.warnings, list).eqls([]);
        }
    });

    it(
        "a collection of numbers in one case and of maths in another is one type, of maths (#2731 item 14)",
        { tags: principle("CHOICES-1.5") },
        async () => {
            // Integer, number and math are one type (LISTS-2.5, LISTS-2.8), so "a collection of T" (CHOICES-1.5) matches:
            // no error, and the items are the widest present, maths.
            for (const [shown, items, first] of [
                ["true", "1, 2", "1"],
                ["false", "x, y", "x"],
            ]) {
                const branches = `
    <booleanInput name="b" prefill="${shown}"/>
    <conditionalContent name="cc"><case condition="$b"><numberList name="x">1 2</numberList></case><else><mathList name="x">x y</mathList></else></conditionalContent>
    `;
                for (const [list, listType] of [
                    [`<list name="l" extend="$cc.x"/>`, "mathList"],
                    [`<list name="l">$cc.x</list>`, "mathList"],
                    [`<mathList name="l" extend="$cc.x"/>`, "mathList"],
                    [`<mathList name="l">$cc.x</mathList>`, "mathList"],
                    [`<group name="l">$cc.x</group>`, "group"],
                ]) {
                    const { textOf, typeOf, diagnostics } = await load(
                        `${branches}<p name="p">${list}</p><p name="first">$cc.x[1]</p><p name="sum"><math>$cc.x[1] + $cc.x[2]</math></p>`,
                    );
                    const label = `${list} (${shown})`;
                    expect(diagnostics.errors, label).eqls([]);
                    expect(diagnostics.warnings, label).eqls([]);
                    expect(await typeOf("l"), label).eq(listType);
                    expect(await textOf("p"), label).eq(items);
                    expect(await textOf("first"), label).eq(first);
                    expect(await textOf("sum"), label).eq(
                        shown === "true" ? "1 + 2" : "x + y",
                    );
                }
            }
        },
    );

    it("a collection of numbers in one case and of texts in another stays two types, and a scalar math and number are one", async () => {
        const { diagnostics } = await load(`
    <booleanInput name="b"/>
    <conditionalContent name="cl"><case condition="$b"><numberList name="x">1 2</numberList></case><else><textList name="x">x y</textList></else></conditionalContent>
    <conditionalContent name="cs"><case condition="$b"><number name="y">1</number></case><else><math name="y">x</math></else></conditionalContent>
    <p><list extend="$cl.x"/></p>
    <p>$cs.y</p>
    `);
        // a `<number>` and a `<math>` of one name are one type, the widest
        // present, as collections of them are (LISTS-2.5, #2781 decision 2)
        expect(codes(diagnostics.errors)).eqls(["doenet-e0094"]);
        expect(
            diagnostics.errors.map(({ message }) => message).join("\n"),
        ).contain(
            "holds `<number>` items in one case of `cl` and `<text>` items",
        );
    });

    it(
        "a scalar tag of a name the branches declare with different tags is the bare form's error, and suggests no form that is an error",
        { tags: principle("REFERENCES-2.1", "CHOICES-1.5") },
        async () => {
            const branches = `
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent>
    <repeat name="r" for="1" valueName="k"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></repeat>
    `;
            for (const [tag, reference] of [
                ["math", "$cc.x"],
                ["text", "$cc.x"],
                ["math", "$r[1].cc.x"],
            ]) {
                const written = `<${tag} extend="${reference}"/>`;
                const { diagnostics } = await load(
                    `${branches}<p name="p">${written}</p>`,
                );
                // the bare form's error on a scalar tag too (CHOICES-1.5, REFERENCES-1.2,
                // #2781 decision 1), with no suggestion of `<math>$cc.x</math>`,
                // itself e0094
                expect(codes(diagnostics.errors), written).eqls([
                    "doenet-e0094",
                ]);
                expect(diagnostics.errors[0].message, written).eq(
                    `\`${reference}\` can't be used: \`x\` is a \`<math>\` in one case of \`cc\` and a \`<text>\` in another, so its type would change with what is shown. Use the same type, or different names.`,
                );
                expect(diagnostics.warnings, written).eqls([]);
            }
        },
    );

    it("an error inside a value tag in a list is the list's error: nothing more where it is read", async () => {
        for (const [source, code] of [
            [`<list name="k"><math><bogus/></math> 3</list>`, "doenet-e0002"],
            [`<math name="k"><mathInput/></math>`, "doenet-e0100"],
            [
                `<list name="k"><math><group><bogus/></group></math> 3</list>`,
                "doenet-e0002",
            ],
        ]) {
            for (const reader of [
                `<list>$k <text>a</text></list>`,
                `<sort>$k <text>a</text></sort>`,
                `<tally>$k <text>a</text></tally>`,
                `<repeat for="$k" type="text" valueName="v"><text>$v</text></repeat>`,
                `<boolean>$k = true</boolean>`,
            ]) {
                const { diagnostics } = await load(
                    `${source}<p name="p">${reader}</p>`,
                );
                expect(codes(diagnostics.errors), source + reader).eqls([code]);
                expect(diagnostics.warnings, source + reader).eqls([]);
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

    it("an empty list takes part in the type of a tally, a shuffle or a repeat's for", async () => {
        const { diagnostics } = await load(`
    <tally name="t1"><textList/><number>3</number></tally>
    <textList name="tl"/>
    <repeat for="$tl 3" valueName="v"><text>[$v]</text></repeat>
    <shuffle><atom symbol="C"/><list/></shuffle>
    `);
        expect(codes(diagnostics.errors)).eqls([
            "doenet-e0076",
            "doenet-e0081",
            "doenet-e0076",
        ]);
        expect(diagnostics.warnings).eqls([]);
    });

    it("a repeat over an empty list of another type than its type says is e0081", async () => {
        const { diagnostics } = await load(`
    <textList name="tl"/>
    <mathList name="ml"/>
    <repeat for="$tl" type="math" valueName="v"><point extend="$v"/></repeat>
    <repeat for="$ml" type="text" valueName="w"><point extend="$w"/></repeat>
    <list name="e"/>
    <repeat for="$e" type="text" valueName="u"><point extend="$u"/></repeat>
    `);
        // as an item of another type would be (REPEATS-2.1)
        expect(codes(diagnostics.errors)).eqls(Array(3).fill("doenet-e0081"));
        expect(diagnostics.warnings).eqls([]);
    });

    it(
        "a repeat over a reference naming nothing: the reference is the error, and the repeat is of no type, whatever type says (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.5"),
                "changed",
            ],
        },
        async () => {
            const { diagnostics } = await load(`
    <list name="e"/>
    <group name="g">$nothing</group>
    <repeat for="$nothing" type="text" valueName="v"><point extend="$v"/></repeat>
    <repeat for="$g" type="text" valueName="x"><point extend="$x"/></repeat>
    <repeat for="$e $nothing" type="text" valueName="w"><point extend="$w"/></repeat>
    `);
            // `$nothing` names nothing whatever the document does: the error at
            // load (DIAGNOSTICS-2.7), a blank in its place, in `for` and in the group's
            // content alike (DIAGNOSTICS-2.5). The repeat iterates over the blank,
            // which is no text, so only the reference's own error; an empty
            // list of maths beside it is a math, not a text.
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0104",
                "doenet-e0104",
                "doenet-e0104",
                "doenet-e0081",
            ]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it("an empty list with no type, standing for a value, is a list of maths", async () => {
        const { diagnostics } = await load(`
    <list name="e"/>
    <boolean><list/></boolean>
    <boolean>$e</boolean>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(codes(diagnostics.warnings)).eqls(Array(2).fill("doenet-w0203"));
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

    it(
        "w0213 sits at the list tag made with extend; a collect with no componentType has its own warning",
        DIAG4,
        async () => {
            const { diagnostics } = await load(`
    <repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
    <list name="w" extend="$r[1].inner[1].a"/>
    <group name="g"><math>1</math></group>
    <list name="l">  <collect from="$g"/></list>
    `);
            // the collect collects nothing, `w0252` at it, and no `w0213` for
            // it (DIAGNOSTICS-2.4)
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0252", UNREAD]);
            const [ofCollect, atTag] = diagnostics.warnings;
            expect(atTag.message).contain("`$r[1].inner[1].a`");
            expect(atTag.position?.start.line).eq(3);
            expect(atTag.position?.start.column).eq(5);
            expect(ofCollect.position?.start.line).eq(5);
            expect(ofCollect.position?.start.column).eq(22);
            expect(diagnostics.errors).eqls([]);
        },
    );
});
