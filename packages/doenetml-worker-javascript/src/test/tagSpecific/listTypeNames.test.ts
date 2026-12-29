import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * What `type` on a `<list>` names (LISTS-2.8): a value type (`math`, `number`,
 * `text`, `boolean`), the tag of an object (with the tags built on it, by
 * the tag written), or `content`. `integer`, a content tag and anything else
 * are `doenet-e0099`; an item the type doesn't admit is `doenet-e0076`; a tag
 * in another case is applied with `doenet-w0197` (TYPES-2.5).
 */
describe("the type a <list> names (LISTS-2.8) @group3", async () => {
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
        return {
            core,
            component,
            textOf,
            diagnostics: getDiagnosticsByType(core),
        };
    }

    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    /** Every diagnostic that is not an info, by code. */
    function problems(diagnostics: ReturnType<typeof getDiagnosticsByType>) {
        return codes([...diagnostics.errors, ...diagnostics.warnings]);
    }

    it(
        "integer, number and math items convert across the value types math and number, with no error",
        { tags: [...principle("LISTS-2.8"), "internal"] },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <p name="pm"><list name="m" type="math"><number>2.5</number> <integer>3</integer> <math>x+1</math> 1/2</list></p>
    <p name="pn"><list name="n" type="number"><math>1/4</math> <integer>3</integer> <number>2</number> 1/3</list></p>
    <p name="pt"><list name="t" type="text"><text>a</text> b</list></p>
    <p name="pb"><list name="b" type="boolean"><boolean>true</boolean> false</list></p>
    <p name="pm2">$m[1] $m[2]</p>
    <p name="pn2">$n[1] $n[4]</p>
    `);
            expect(problems(diagnostics)).eqls([]);
            expect((await component("m")).componentType).eq("mathList");
            expect((await component("n")).componentType).eq("numberList");
            expect((await component("t")).componentType).eq("textList");
            expect((await component("b")).componentType).eq("booleanList");
            expect(await textOf("pm")).eq("2.5, 3, x + 1, 1/2");
            // a `<math>` in a number list holds its numerical value, and text is
            // read as numbers
            expect((await component("n")).stateValues.numbers).eqls([
                0.25,
                3,
                2,
                1 / 3,
            ]);
            expect(await textOf("pt")).eq("a, b");
            expect(await textOf("pb")).eq("true, false");
        },
    );

    it(
        "a math in a number list with no numerical value is NaN, still no error",
        { tags: [...principle("LISTS-2.8"), "internal"] },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="n" type="number"><math>x</math> 2</list>
    `);
            expect(problems(diagnostics)).eqls([]);
            const numbers = (await component("n")).stateValues.numbers;
            expect(numbers[0]).toBeNaN();
            expect(numbers[1]).eq(2);
        },
    );

    it(
        "text and boolean read an item as their tag does: one the tag can't read is e0076",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="t" type="text"><line through="(0,0) (1,1)"/></list>
    <list name="b" type="boolean"><circle/></list>
    <list name="c" type="boolean"><point>(1,2)</point> true</list>
    `);
            expect((await component("t")).componentType).eq("_error");
            expect((await component("b")).componentType).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
            ]);
            // a point is not true or false: a blank with a warning, as in
            // a `<boolean>` (VALUES-1.4)
            expect((await component("c")).componentType).eq("booleanList");
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0203"]);
        },
    );

    it(
        "type=integer is e0099 suggesting number, and a content tag e0099 suggesting content",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <p name="pi"><list name="i" type="integer">1 2</list></p>
    <div name="dp"><list name="lp" type="p"><p>one</p><p>two</p></list></div>
    <div name="ds"><list name="ls" type="section"><section><p>s</p></section></list></div>
    `);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0099",
                "doenet-e0099",
                "doenet-e0099",
            ]);
            expect(problems(diagnostics)).eqls([
                "doenet-e0099",
                "doenet-e0099",
                "doenet-e0099",
            ]);
            const allowed = '"math", "number", "text", "boolean", "content"';
            expect(diagnostics.errors[0].message).eq(
                `\`type="integer"\` names no type of list: a \`<list>\`'s \`type\` is one of ${allowed}, or the tag of an object, such as \`point\` or \`atom\`. Write \`type="number"\`: integers, numbers and maths are one type. It is ignored, and the list's type is decided from what it holds.`,
            );
            expect(diagnostics.errors[1].message).eq(
                `\`type="p"\` names no type of list: a \`<list>\`'s \`type\` is one of ${allowed}, or the tag of an object, such as \`point\` or \`atom\`. Write \`type="content"\`: all content is one type. It is ignored, and the list's type is decided from what it holds.`,
            );
            expect(diagnostics.errors[2].message).toContain(
                '`type="section"` names no type of list',
            );
            expect(diagnostics.errors[2].message).toContain(
                'Write `type="content"`',
            );
            // ignored: the type is decided from what the list holds
            expect((await component("i")).componentType).eq("mathList");
            expect(await textOf("pi")).eq("1, 2");
            expect((await component("lp")).componentType).eq("list");
            expect((await component("ls")).componentType).eq("list");
        },
    );

    it(
        "a tag that is neither a value type, an object nor content is e0099 with no suggestion",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { diagnostics } = await load(`
    <list name="g" type="group">1 2</list>
    <list name="mi" type="mathInput">1 2</list>
    <list name="r" type="repeat">1 2</list>
    <list name="s" type="sum">1 2</list>
    <list name="tl" type="textList">1 2</list>
    <list name="ba" type="banana">1 2</list>
    `);
            expect(codes(diagnostics.errors)).eqls(
                Array(6).fill("doenet-e0099"),
            );
            for (const error of diagnostics.errors) {
                expect(error.message).not.toContain("Write `type=");
            }
            expect(diagnostics.errors[0].message).toContain(
                '`type="group"` names no type of list',
            );
        },
    );

    it(
        "type=polygon takes a triangle and a rectangle",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <graph>
      <list name="l" type="polygon">
        <triangle name="t" />
        <rectangle name="r" />
        <polygon name="q" vertices="(0,0) (1,0) (1,1) (0,1)" />
      </list>
    </graph>
    <p name="p">$l.numItems</p>
    <p name="p2">$l[2].numVertices</p>
    `);
            expect(problems(diagnostics)).eqls([]);
            expect((await component("l")).componentType).eq("list");
            expect(await textOf("p")).eq("3");
            expect(await textOf("p2")).eq("4");
        },
    );

    it(
        "type=triangle takes a triangle, not a rectangle or a polygon with three vertices",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <graph>
      <list name="ok" type="triangle"><triangle /></list>
      <list name="r" type="triangle"><rectangle /></list>
      <list name="q" type="triangle"><polygon vertices="(0,0) (1,0) (0,1)" /></list>
    </graph>
    `);
            expect((await component("ok")).componentType).eq("list");
            expect((await component("r")).componentType).eq("_error");
            expect((await component("q")).componentType).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has `type="triangle"` and a `<rectangle>`. Give each type a `<list>` of its own.',
            );
            expect(diagnostics.errors[1].message).eq(
                '`<list>` takes items of one type, but it has `type="triangle"` and a `<polygon>`. Give each type a `<list>` of its own.',
            );
        },
    );

    it(
        "an object type takes a reference to an object built on it, and refuses text and other objects",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <atom name="H" symbol="H" />
    <p name="p1"><list name="l1" type="atom">$H <atom symbol="He" /></list></p>
    <list name="l2" type="atom">$H hello</list>
    <list name="l3" type="line"><point /></list>
    <list name="l4" type="line">a b</list>
    `);
            expect((await component("l1")).componentType).eq("list");
            expect(await textOf("p1")).toContain("H");
            for (const name of ["l2", "l3", "l4"]) {
                expect((await component(name)).componentType, name).eq(
                    "_error",
                );
            }
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has `type="atom"` and `hello` (read as a `<text>`). Give each type a `<list>` of its own.',
            );
            expect(diagnostics.errors[1].message).eq(
                '`<list>` takes items of one type, but it has `type="line"` and a `<point>`. Give each type a `<list>` of its own.',
            );
        },
    );

    it(
        "the items of a list of a type written are of that type, read through a reference or written in another list (TYPES-2.1)",
        { tags: principle("TYPES-2.1", "LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <graph>
      <list name="l" type="polygon"><triangle /></list>
      <list name="r" type="triangle">$l</list>
      <list name="w" type="triangle"><list type="polygon"><triangle /></list></list>
      <list name="ok" type="polygon">$l <list type="triangle"><triangle /></list></list>
    </graph>
    `);
            expect((await component("l")).componentType).eq("list");
            expect((await component("r")).componentType).eq("_error");
            expect((await component("w")).componentType).eq("_error");
            expect((await component("ok")).componentType).eq("list");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has `type="triangle"` and a `<polygon>`. Give each type a `<list>` of its own.',
            );
        },
    );

    it(
        "a repeat over a list of polygons reads each item's own properties, and a sort by a property polygons lack is w0198 (TYPES-2.1)",
        { tags: principle("TYPES-2.1", "LISTS-2.8") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <graph>
      <list name="l" type="polygon"><triangle vertices="(0,0) (1,0) (0,1)" /><polygon vertices="(0,0) (2,0) (2,2) (0,2)" /></list>
      <list name="rs" type="polygon"><rectangle width="4" /><rectangle width="2" /></list>
    </graph>
    <p name="p"><repeat for="$l" valueName="v"><number>$v.numVertices</number></repeat></p>
    <p name="pw"><repeat for="$rs" valueName="v"><number>$v.width</number></repeat></p>
    <sort name="s" sortByProp="width">$rs</sort>
    `);
            expect(await textOf("p")).eq("3, 4");
            expect(await textOf("pw")).eq("4, 2");
            // its items are polygons, which have no `width` (an item added
            // later may be any polygon)
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0198"]);
            expect(diagnostics.warnings[0].message).contain("`<polygon>`");
        },
    );

    it(
        "type=content takes a <p> and a section, shown one after another",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <div name="d"><list name="l" type="content"><p>one</p><section><title>S</title><p>two</p></section><group><p>three</p><p>four</p></group></list></div>
    <p name="p">$l.numItems</p>
    <p name="p1">$l[1].text</p>
    <p name="p2">$l[2].title</p>
    <list name="m" type="content"><p>one</p><math>x</math></list>
    `);
            expect((await component("l")).componentType).eq("list");
            expect((await component("l")).stateValues.asList).eq(false);
            expect(await textOf("p")).eq("3");
            expect(await textOf("p1")).eq("one");
            expect(await textOf("p2")).eq("S");
            expect((await component("m")).componentType).eq("_error");
            expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has `type="content"` and a `<math>`. Give each type a `<list>` of its own.',
            );
        },
    );

    it(
        "type=point, vector and interval are object tags with their typed lists",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="p" type="point"><point>(1,2)</point> <equilibriumPoint>(3,4)</equilibriumPoint> (5,6)</list>
    <list name="v" type="vector">(1,2)</list>
    <list name="i" type="interval">(1,2)</list>
    `);
            expect(problems(diagnostics)).eqls([]);
            expect((await component("p")).componentType).eq("pointList");
            expect((await component("v")).componentType).eq("vectorList");
            expect((await component("i")).componentType).eq("intervalList");
        },
    );

    it(
        "a type in another case is applied with w0197",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="a" type="Atom"><atom symbol="H" /></list>
    <list name="c" type="Content"><p>one</p></list>
    <list name="m" type="Math">1 2</list>
    `);
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([
                "doenet-w0197",
                "doenet-w0197",
                "doenet-w0197",
            ]);
            expect((await component("a")).componentType).eq("list");
            expect((await component("c")).componentType).eq("list");
            expect((await component("m")).componentType).eq("mathList");
        },
    );

    it(
        "each typed empty list beside an item of another type is e0076 (LISTS-1.8)",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="em" type="math" />
    <list name="en" type="number" />
    <list name="et" type="text" />
    <list name="eb" type="boolean" />
    <list name="ep" type="point" />
    <list name="ea" type="atom" />
    <list name="eq" type="polygon" />
    <list name="ec" type="content" />

    <list name="l1">$em <text>a</text></list>
    <list name="l2">$en <text>a</text></list>
    <list name="l3">$et <math>x</math></list>
    <list name="l4">$eb <math>x</math></list>
    <list name="l5">$ep <math>x</math></list>
    <list name="l6">$ea <p>a</p></list>
    <list name="l7">$eq <line /></list>
    <list name="l8">$ec <math>x</math></list>
    <list name="l9" type="line">$em</list>
    <list name="l10" type="triangle">$eq</list>
    <list name="l11" type="content">$ea</list>
    <list name="l12" type="atom">$ec</list>
    `);
            for (const name of [
                "em",
                "en",
                "et",
                "eb",
                "ep",
                "ea",
                "eq",
                "ec",
            ]) {
                expect((await component(name)).componentType, name).not.eq(
                    "_error",
                );
            }
            for (let i = 1; i <= 12; i++) {
                expect((await component(`l${i}`)).componentType, `l${i}`).eq(
                    "_error",
                );
            }
            expect(codes(diagnostics.errors)).eqls(
                Array(12).fill("doenet-e0076"),
            );
            const messages = diagnostics.errors.map((e) => e.message);
            expect(messages[5]).eq(
                "`<list>` takes items of one type, but it has a `<atom>` and a `<p>`. Give each type a `<list>` of its own.",
            );
            expect(messages[6]).eq(
                "`<list>` takes items of one type, but it has a `<polygon>` and a `<line>`. Give each type a `<list>` of its own.",
            );
            expect(messages[7]).eq(
                "`<list>` takes items of one type, but it has an empty list of content and a `<math>`. Give each type a `<list>` of its own.",
            );
            expect(messages[9]).eq(
                '`<list>` takes items of one type, but it has `type="triangle"` and a `<polygon>`. Give each type a `<list>` of its own.',
            );
            expect(messages[11]).eq(
                '`<list>` takes items of one type, but it has `type="atom"` and an empty list of content. Give each type a `<list>` of its own.',
            );
        },
    );

    it(
        "a typed empty list beside items of its own type is no error, and renders nothing",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, textOf, diagnostics } = await load(`
    <p name="p1">[<list name="ea" type="atom" />]</p>
    <p name="d">[<list name="ec" type="content" />]</p>
    <p name="p2">$ea.numItems $ec.numItems</p>
    <p name="p3"><list name="l1">$ea <atom symbol="H" /></list></p>
    <list name="l2">$ec <p>a</p></list>
    <list name="l3" type="polygon"><list name="inner" /><triangle /></list>
    `);
            expect(problems(diagnostics)).eqls([]);
            expect(await textOf("p1")).eq("[]");
            expect(await textOf("d")).eq("[]");
            expect(await textOf("p2")).eq("0 0");
            expect((await component("ea")).componentType).eq("list");
            expect((await component("ec")).componentType).eq("list");
            expect((await component("l1")).componentType).eq("list");
            expect((await component("l2")).componentType).eq("list");
            expect((await component("l3")).componentType).eq("list");
            // an empty list with no type written in a list of polygons is a
            // list of polygons (#2735)
            expect((await component("inner")).componentType).eq("list");
        },
    );

    it(
        "an empty list of content, typed or untyped in a list of content, holds nothing to compare in a sort, and beside a math is e0076/e0081",
        { tags: principle("LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="ec" type="content" />
    <sort name="s1" sortByProp="text"><p>b</p>$ec<p>a</p></sort>
    <sort name="s2" sortByProp="text">$ec</sort>
    <sort name="s3">$ec<p>b</p><p>a</p></sort>
    <repeat name="r" for="$ec 1" valueName="v"><p>$v</p></repeat>
    <list name="lc" type="content"><list name="e" /><p>c</p></list>
    <repeat name="r2" for="$e 1" valueName="v"><p>$v</p></repeat>
    <list name="l4">$e <math>1</math></list>
    `);
            expect((await component("s1")).stateValues.numItems).eq(2);
            expect((await component("s2")).stateValues.numItems).eq(0);
            // content with nothing to compare it by; then the two mixes each
            // of `$ec` and of `$e`, an empty list with no `type` written in a
            // list of content, so itself a list of content (#2735), which the
            // messages name as such, not as a `type` the author did not write
            const errors = [...diagnostics.errors].sort((a, b) =>
                (a.code ?? "").localeCompare(b.code ?? ""),
            );
            expect(codes(errors)).eqls([
                "doenet-e0076",
                "doenet-e0080",
                "doenet-e0081",
                "doenet-e0081",
            ]);
            expect(errors[0].message).eq(
                "`<list>` takes items of one type, but it has an empty list of content and a `<math>`. Give each type a `<list>` of its own.",
            );
            expect(errors[1].message).contain("`<p>` is content");
            const repeatMessage =
                "The `for` of a `<repeat>` holds items of one type, but it has an empty list of content and `1` (read as a `<math>`). Give each type a `<repeat>` of its own.";
            expect(errors[2].message).eq(repeatMessage);
            expect(errors[3].message).eq(repeatMessage);
        },
    );

    it(
        "an attribute a list of objects doesn't take is e0004, and type is not one",
        { tags: principle("DIAGNOSTICS-2.8", "LISTS-2.8") },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="l1" type="atom" asList="false"><atom symbol="H" /></list>
    <list name="l2" type="atom" displayDigits="3"><atom symbol="H" /></list>
    `);
            expect((await component("l1")).componentType).eq("list");
            // made as if it weren't written (DIAGNOSTICS-2.8)
            expect((await component("l2")).componentType).eq("list");
            expect(codes(diagnostics.errors)).eqls(["doenet-e0004"]);
        },
    );
});
