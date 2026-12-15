import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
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
 * `<list>`, the one tag for a list (LISTS-1.8): its entry type is decided at
 * load, and it is made the typed list of that type, so each behavior of the
 * typed lists is checked written as `<list>`.
 */
describe("list tag tests @group3", async () => {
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
        async function component(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
            core,
            doenetML,
        );
        return {
            core,
            resolvePathToNodeIdx,
            textOf,
            component,
            diagnostics,
        };
    }

    /** The codes of the diagnostics of `type`. */
    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    it(
        "text alone is a math list, written as <list>",
        { tags: ["internal"] },
        async () => {
            const {
                core,
                resolvePathToNodeIdx,
                textOf,
                component,
                diagnostics,
            } = await load(`
    <p name="p"><list name="l">1, x+1, 2z</list></p>
    <p name="p2">$l[2] $l.numItems</p>
    `);
            expect(await textOf("p")).eq("1, x + 1, 2 z");
            expect(await textOf("p2")).eq("x + 1 3");
            const l = await component("l");
            expect(l.componentType).eq("mathList");
            expect(
                (core as any).core._components[await resolvePathToNodeIdx("l")]
                    .doenetAttributes.writtenAs,
            ).eq("list");
            expect(l.stateValues.maths.map((math: any) => math.tree)).eqls([
                1,
                ["+", "x", 1],
                ["*", 2, "z"],
            ]);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it("type says the entry type, each a typed list", async () => {
        const { textOf, component } = await load(`
    <p name="pm"><list name="m" type="math">1/2, x</list></p>
    <p name="pn"><list name="n" type="number" displayDigits="3">1/3, 2</list></p>
    <p name="pt"><list name="t" type="text">red, green</list></p>
    <p name="pb"><list name="b" type="boolean">true false</list></p>
    <p name="pp"><list name="pt2" type="point">(1,2) (3,4)</list></p>
    <p name="pv"><list name="v" type="vector">(1,2) (3,4)</list></p>
    <p name="pi"><list name="i" type="interval">(1,2) [3,4]</list></p>
    `);
        expect(await textOf("pm")).eq("1/2, x");
        expect(await textOf("pn")).eq("0.333, 2");
        expect(await textOf("pt")).eq("red, green");
        expect(await textOf("pb")).eq("true, false");
        expect(await textOf("pp")).eq("(1, 2), (3, 4)");
        expect(await textOf("pv")).eq("(1, 2), (3, 4)");
        expect(await textOf("pi")).eq("(1, 2), [3, 4]");
        const types: Record<string, string> = {
            m: "mathList",
            n: "numberList",
            t: "textList",
            b: "booleanList",
            pt2: "pointList",
            v: "vectorList",
            i: "intervalList",
        };
        for (const [name, type] of Object.entries(types)) {
            expect((await component(name)).componentType, name).eq(type);
        }
    });

    it("the components in it decide the type, with text beside them read as it", async () => {
        const { textOf, component } = await load(`
    <point name="P">(1,2)</point>
    <number name="n">3</number>
    <text name="t">hello</text>
    <p name="p1"><list name="l1"><point>(5,6)</point> (3,4)</list></p>
    <p name="p2"><list name="l2">$P (7,8)</list></p>
    <p name="p3"><list name="l3">$n 1/4</list></p>
    <p name="p4"><list name="l4">$t world</list></p>
    <p name="p5"><list name="l5"><math>x</math> 1/4</list></p>
    `);
        expect(await textOf("p1")).eq("(5, 6), (3, 4)");
        expect(await textOf("p2")).eq("(1, 2), (7, 8)");
        expect(await textOf("p3")).eq("3, 0.25");
        expect(await textOf("p4")).eq("hello, world");
        expect(await textOf("p5")).eq("x, 1/4");
        expect((await component("l1")).componentType).eq("pointList");
        expect((await component("l2")).componentType).eq("pointList");
        expect((await component("l3")).componentType).eq("numberList");
        expect((await component("l4")).componentType).eq("textList");
        expect((await component("l5")).componentType).eq("mathList");
    });

    it("an extend or copy takes its source's type", async () => {
        const { textOf, component } = await load(`
    <point name="P">(1,2)</point>
    <polygon name="poly" vertices="(1,2) (3,4) (5,6)"/>
    <list name="t" type="text">a b</list>
    <p name="p1"><list name="l1" extend="$P.xs"/></p>
    <p name="p2"><list name="l2" extend="$poly.vertices"/></p>
    <p name="p3"><list name="l3" extend="$t"/></p>
    <p name="p4"><list name="l4" copy="$t"/></p>
    <p name="p5"><list name="l5">$t c</list></p>
    <p name="p6"><list name="l6">$poly.vertices[2] (0,0)</list></p>
    `);
        expect(await textOf("p1")).eq("1, 2");
        expect(await textOf("p2")).eq("(1, 2), (3, 4), (5, 6)");
        expect(await textOf("p3")).eq("a, b");
        expect(await textOf("p4")).eq("a, b");
        expect(await textOf("p5")).eq("a, b, c");
        expect(await textOf("p6")).eq("(3, 4), (0, 0)");
        expect((await component("l1")).componentType).eq("mathList");
        expect((await component("l2")).componentType).eq("pointList");
        expect((await component("l3")).componentType).eq("textList");
        expect((await component("l4")).componentType).eq("textList");
        expect((await component("l5")).componentType).eq("textList");
        expect((await component("l6")).componentType).eq("pointList");
    });

    it("a list inside a list is flattened, and an entry of one is read", async () => {
        const { textOf } = await load(`
    <p name="p1"><list name="l1"><list type="text">a b</list> c</list></p>
    <list name="t" type="text">x y</list>
    <p name="p2"><list name="l2">$t[2] z</list></p>
    <p name="p3"><list name="l3">1 <list>2, 3</list> 4</list></p>
    <p name="p4"><list name="l4"><select numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select> <collect from="$l3" componentType="math"/> 5</list></p>
    <p name="n4">$l4.numItems</p>
    `);
        expect(await textOf("p1")).eq("a, b, c");
        expect(await textOf("p2")).eq("y, z");
        expect(await textOf("p3")).eq("1, 2, 3, 4");
        // a select of several and a collect give their entries one by one
        expect(await textOf("p4")).eq("1, 1, 1, 2, 3, 4, 5");
        expect(await textOf("n4")).eq("7");
    });

    it("unordered and maxNumber", async () => {
        const { textOf } = await load(`
    <p name="p1"><boolean name="b1"><list unordered>x y z</list> = <list>z x y</list></boolean></p>
    <p name="p2"><boolean name="b2"><list>x y z</list> = <list>z x y</list></boolean></p>
    <p name="p3"><list name="l" maxNumber="2">a b c</list> $l.maxNumber</p>
    <p name="p4"><list name="u" unordered>1 2</list> $u.unordered</p>
    `);
        expect(await textOf("p1")).eq("true");
        expect(await textOf("p2")).eq("false");
        expect(await textOf("p3")).eq("a, b 2");
        expect(await textOf("p4")).eq("1, 2 true");
    });

    it("an input bound to an entry writes back to it", async () => {
        const { core, resolvePathToNodeIdx, textOf } = await load(`
    <p name="p"><list name="l">1 x 3</list></p>
    <mathInput name="mi" bindValueTo="$l[2]"/>
    <p name="p2"><list name="t" type="text">a b</list></p>
    `);
        await updateMathInputValue({
            latex: "y^2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await textOf("p")).eq("1, y², 3");
    });

    it("the math parsing attributes of a math list", async () => {
        const { textOf } = await load(`
    <p name="p1"><list>xy f(x)</list></p>
    <p name="p2"><list splitSymbols="false" functionSymbols="h">xy h(x) f(x)</list></p>
    `);
        expect(await textOf("p1")).eq("x y, f(x)");
        expect(await textOf("p2")).eq("xy, h(x), f x");
    });

    it("number display attributes on a number list", async () => {
        const { textOf } = await load(`
    <p name="p1"><list type="number" displayDecimals="2">1/3 2</list></p>
    <p name="p2"><list type="number" displayDigits="2" padZeros>1/3 2</list></p>
    `);
        expect(await textOf("p1")).eq("0.33, 2");
        expect(await textOf("p2")).eq("0.33, 2.0");
    });

    it("an entry of a list of points or vectors in a graph is dragged", async () => {
        const { core, resolvePathToNodeIdx, textOf } = await load(`
    <graph>
      <list name="pl" type="point">(1,2) (3,4)</list>
      <list name="vl"><vector>(1,1)</vector></list>
    </graph>
    <p name="p1">$pl</p>
    <p name="p2">$vl</p>
    `);
        await core.requestAction({
            componentIdx: await resolvePathToNodeIdx("pl"),
            actionName: "movePoint",
            args: { x: 5, y: 6, listEntryIndex: 1 },
        });
        await core.requestAction({
            componentIdx: await resolvePathToNodeIdx("vl"),
            actionName: "moveVector",
            args: { headcoords: [2, 3], listEntryIndex: 0 },
        });
        expect(await textOf("p1")).eq("(1, 2), (5, 6)");
        expect(await textOf("p2")).eq("(2, 3)");
    });

    it("items of more than one type are e0076", async () => {
        const { component, diagnostics } = await load(`
    <list name="l1"><point/><text>a</text></list>
    <list name="l2" type="point"><line through="(0,0) (1,1)"/></list>
    `);
        expect((await component("l1")).componentType).eq("_error");
        expect((await component("l2")).componentType).eq("_error");
        const messages = diagnostics.errors.map((e) => e.message);
        expect(codes(diagnostics.errors)).eqls([
            "doenet-e0076",
            "doenet-e0076",
        ]);
        expect(messages[0]).eq(
            "`<list>` takes items of one type, but it has a `<point>` and a `<text>`. Give each type a `<list>` of its own.",
        );
        expect(messages[1]).eq(
            '`<list>` takes items of one type, but it has `type="point"` and a `<line>`. Give each type a `<list>` of its own.',
        );
    });

    it(
        "an attribute the list's type doesn't take is e0004",
        { tags: principle("DIAGNOSTICS-2.8") },
        async () => {
            const doenetML = `
    <p name="p1"><list name="l1" type="text" displayDigits="3">a b</list></p>
    <p name="p2"><list name="l2" type="number" splitSymbols="false">1 2</list></p>
    <list name="l3" draggable>1 2</list>
    <list name="l4" displayDigits="3">1 2</list>
    `;
            const { component, diagnostics, textOf } = await load(doenetML);
            // each is made as if the attribute weren't written (DIAGNOSTICS-2.8)
            expect((await component("l1")).componentType).eq("textList");
            expect((await component("l2")).componentType).eq("numberList");
            expect((await component("l3")).componentType).eq("mathList");
            expect((await component("l4")).componentType).eq("mathList");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0004",
                "doenet-e0004",
                "doenet-e0004",
            ]);
            // `draggable` is no attribute of any list, so is found first, as
            // the tag's attributes are read
            expect(diagnostics.errors.map((e) => e.message).sort()).eqls([
                'Invalid attribute "displayDigits" for a component of type `<list>`.',
                'Invalid attribute "draggable" for a component of type `<list>`.',
                'Invalid attribute "splitSymbols" for a component of type `<list>`.',
            ]);
            // each at the attribute
            expect(
                diagnostics.errors
                    .map((e) =>
                        doenetML.substring(
                            e.position!.start.offset!,
                            e.position!.end.offset!,
                        ),
                    )
                    .sort(),
            ).eqls([`displayDigits="3"`, `draggable`, `splitSymbols="false"`]);
            expect(await textOf("p1")).eq("a, b");
            expect(await textOf("p2")).eq("1, 2");
        },
    );

    // An invalid attribute value is an error here (#3072 asks about the others). The list still decides
    // its type from what it holds. (An object tag, as `line`, is a type,
    // LISTS-2.8: `listTypeNames.test.ts`.)
    it("a type in another case is applied with a warning, one naming no type is an error and ignored", async () => {
        const { component, textOf, diagnostics } = await load(`
    <list name="l1" type="Text">a b</list>
    <p name="p2"><list name="l2" type="banana">a b</list></p>
    <p name="p3"><list name="l3" type="banana"><point>(1,2)</point><point>(3,4)</point></list></p>
    `);
        expect((await component("l1")).componentType).eq("textList");
        expect((await component("l2")).componentType).eq("mathList");
        expect((await component("l3")).componentType).eq("pointList");
        expect(await textOf("p2")).eq("a, b");
        expect(await textOf("p3")).eq("(1, 2), (3, 4)");
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0197"]);
        expect(codes(diagnostics.errors)).eqls([
            "doenet-e0099",
            "doenet-e0099",
        ]);
        expect(diagnostics.errors[0].message).eq(
            '`type="banana"` names no type of list: a `<list>`\'s `type` is one of "math", "number", "text", "boolean", "content", or the tag of an object, such as `point` or `atom`. It is ignored, and the list\'s type is decided from what it holds.',
        );
    });

    it("only numItems counts a <list>; a property it doesn't have is an error", async () => {
        const { textOf, diagnostics } = await load(`
    <list name="l">a b c</list>
    <mathList name="ml">a b c</mathList>
    <p name="p1">$l.numItems</p>
    <p name="p2">$l.numComponents</p>
    <p name="p3">$ml.numItems $ml.numItems</p>
    <p name="p4">$l.xs</p>
    `);
        expect(await textOf("p1")).eq("3");
        expect(await textOf("p2")).eq("＿");
        expect(await textOf("p3")).eq("3 3");
        expect(await textOf("p4")).eq("＿");
        expect(codes(diagnostics.errors)).eqls([
            "doenet-w0200",
            "doenet-w0200",
        ]);
        expect(diagnostics.errors[0].message).eq(
            "`$l.numComponents` names nothing: a `<list>` counts its items with `numItems`, not `numComponents`. Write `$l.numItems`.",
        );
        expect(diagnostics.errors[1].message).eq(
            "`$l.xs` names nothing: a `<list>` has no property `xs` of its own, and a property after it does not reach into its items. To read it from one item, give its index, such as `$l[1].xs`.",
        );
    });

    it("an <li> directly in a <list> is a warning suggesting <ul> or <ol>", async () => {
        const { textOf, diagnostics } = await load(`
    <p name="p"><list>1 <li>a</li> 2</list></p>
    <ul name="u"><li>b</li></ul>
    `);
        expect(await textOf("p")).eq("1, 2");
        expect(codes(diagnostics.warnings)).eqls(["doenet-w0212"]);
        expect(diagnostics.warnings[0].message).contain("`<ul>`");
    });

    it("messages name <list extend> for a list-valued thing", async () => {
        const { diagnostics } = await load(`
    <point name="P">(1,2)</point>
    <list name="l">1 2</list>
    <group name="g1" extend="$P.xs"/>
    <group name="g2" extend="$l"/>
    <math name="m" extend="$l"/>
    `);
        const messages = diagnostics.errors.map((e) => e.message);
        expect(messages[0]).eq(
            'A `<group>` can\'t be made from `$P.xs`, a `<list>`: a `<list>` holds many things, and keeps its kind when a tag is made from it. To put it in a group, write `<group>$P.xs</group>`, with anything else the group holds beside it. To show the same `<list>` again, write `<list extend="$P.xs"/>`.',
        );
        expect(messages[1]).contain('write `<list extend="$l"/>`');
        expect(messages[2]).eq(
            'A `<math>` can be made from a `<list>` only when it holds one component, and `$l` holds 2. To use one of them, write `$l[1]` or name it. To keep them all, write `<list extend="$l"/>`.',
        );
    });

    it(
        "children in an extend of a list of values are entries after its source's (REFERENCES-1.9)",
        { tags: ["internal"] },
        async () => {
            const { component, diagnostics } = await load(`
    <list name="a">1, 2</list>
    <list name="l" extend="$a"><math>3</math></list>
    `);
            expect((await component("l")).componentType).eq("mathList");
            expect(diagnostics.errors).eqls([]);
            expect(
                (await component("l")).stateValues.maths.map(
                    (m: any) => m.tree,
                ),
            ).eqls([1, 2, 3]);
        },
    );

    it("a list made from what a branch shows (CHOICES-1.5), and e0071 suggesting it", async () => {
        const { core, resolvePathToNodeIdx, textOf, diagnostics } = await load(`
    <booleanInput name="b">true</booleanInput>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case>
      <else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>4</math></option></select></else>
    </conditionalContent>
    <p name="p"><list name="l" extend="$cc.x"/></p>
    <p name="p2"><repeat name="r" extend="$cc.x"/></p>
    `);
        expect(await textOf("p")).eq("1, 2");
        expect(codes(diagnostics.errors)).eqls(["doenet-e0071"]);
        expect(diagnostics.errors[0].message).contain(
            'To keep what is shown as a list, write `<list extend="$cc.x"/>`.',
        );
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect((await textOf("p")).split(", ").sort()).eqls(["3", "4"]);
    });

    it("a list made from what a branch shows takes the type of what the branches hold", async () => {
        // each branch's `x` is a collection of one type of item (CHOICES-1.5); a one-pick `<select>` or a `<group>` of one in a branch
        // is not a collection (CHOICES-1.8, LISTS-2.4), so it would be `doenet-e0094`,
        // in this form as in `<list>$cc.x</list>`
        // (`collectionDescriptionAtLoad.test.ts`)
        const { core, resolvePathToNodeIdx, textOf, component, diagnostics } =
            await load(`
    <booleanInput name="b">true</booleanInput>
    <graph>
      <conditionalContent name="cc">
        <case condition="$b"><repeat name="x" for="1 2" valueName="v"><point>($v, 1)</point></repeat></case>
        <else><repeat name="x" for="7" valueName="v"><point>($v, 7)</point></repeat></else>
      </conditionalContent>
      <list name="pts" extend="$cc.x"/>
    </graph>
    <p name="p">$pts</p>
    <conditionalContent name="cc2">
      <case condition="$b"><repeat name="y" for="1 2" valueName="v"><p>para $v</p></repeat></case>
      <else><repeat name="y" for="3" valueName="v"><p>para $v</p></repeat></else>
    </conditionalContent>
    <list name="paras" extend="$cc2.y"/>
    <p name="p2">$paras[2].text, $paras.numItems</p>
    <conditionalContent name="cc3">
      <case condition="$b"><select name="z" numToSelect="2"><option><atom symbol="H"/></option><option><atom symbol="C"/></option></select></case>
      <else><repeat name="z" for="1"><atom symbol="O"/></repeat></else>
    </conditionalContent>
    <list name="atoms" extend="$cc3.z"/>
    <p name="p3">$atoms.numItems: $atoms[1].symbol</p>
    <p name="p4">$atoms[2].symbol</p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(diagnostics.warnings).eqls([]);
        expect((await component("pts")).componentType).eq("pointList");
        expect(await textOf("p")).eq("(1, 1), (2, 1)");
        expect((await component("paras")).componentType).eq("list");
        expect(await textOf("p2")).eq("para 2, 2");
        expect((await component("atoms")).componentType).eq("list");
        expect(
            [(await textOf("p3")).slice(-1), await textOf("p4")].sort(),
        ).eqls(["C", "H"]);
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await textOf("p")).eq("(7, 7)");
        expect((await textOf("p2")).endsWith(", 1")).eq(true);
        expect(await textOf("p3")).eq("1: O");
    });

    it("a list made from a name in a case with no else is empty while no case is shown, and takes the type the case holds", async () => {
        // `e0071` suggests `<list extend="$cc.r"/>` for `<repeat
        // extend="$cc.r"/>`; with no `<else>`, `r` names nothing while no
        // case is shown
        const { core, resolvePathToNodeIdx, textOf, component, diagnostics } =
            await load(`
    <booleanInput name="b">true</booleanInput>
    <booleanInput name="c">false</booleanInput>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat></case>
    </conditionalContent>
    <list name="l" extend="$cc.r"/>
    <p name="p">$l.numItems: $l</p>
    <p name="p2">$l[2].name</p>
    <conditionalContent name="cc2">
      <case condition="$c"><list name="z"><atom symbol="C"/><atom symbol="O"/></list></case>
    </conditionalContent>
    <list name="l2" extend="$cc2.z"/>
    <p name="q">$l2.numItems: $l2</p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect((await component("l")).componentType).eq("list");
        expect(await textOf("p")).eq("2: H, He");
        expect(await textOf("p2")).eq("Helium");
        // shown later: its items, with no blank beside them
        expect((await component("l2")).componentType).eq("list");
        expect(await textOf("q")).eq("1: ＿");
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("c"),
            core,
        });
        expect(await textOf("q")).eq("2: C, O");
        // hidden: a blank, as a reference to a name in a case not shown is,
        // with no loop between the list and what it is made from
        for (const name of ["b", "c"]) {
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        expect(await textOf("p")).eq("1: ＿");
        expect(await textOf("q")).eq("1: ＿");
        expect(getDiagnosticsByType(core).errors).eqls([]);
        // shown again
        for (const name of ["b", "c"]) {
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        expect(await textOf("p")).eq("2: H, He");
        expect(await textOf("q")).eq("2: C, O");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });

    it("an orbitalDiagram's text is a math list", async () => {
        const { component } = await load(`
    <orbitalDiagram name="o">(u d) (u) ()</orbitalDiagram>
    `);
        expect((await component("o")).stateValues.value).eqls([
            { orbitalText: "", boxes: ["UD"] },
            { orbitalText: "", boxes: ["U"] },
            { orbitalText: "", boxes: [""] },
        ]);
    });

    it(
        "a tupleList is a math list of tuples, which checks its brackets",
        { tags: ["internal"] },
        async () => {
            const { textOf, component, diagnostics } = await load(`
    <p name="p1"><tupleList name="t1">(1,2) (3,4)</tupleList></p>
    <p name="p2"><tupleList name="t2">(1,2), (3,4)</tupleList></p>
    <p name="p3"><tupleList name="t3">(1,2 (3,4)</tupleList></p>
    `);
            expect(await textOf("p1")).eq("(1, 2), (3, 4)");
            expect(await textOf("p2")).eq("(1, 2), (3, 4)");
            expect(
                (await component("t1")).stateValues.maths.map(
                    (m: any) => m.tree,
                ),
            ).eqls([
                ["tuple", 1, 2],
                ["tuple", 3, 4],
            ]);
            expect(codes(diagnostics.warnings)).eqls(["doenet-i0058"]);
        },
    );

    // A math is one value; several values are a list (option D). Each math
    // child of a list is one entry, never merged into several.
    it("each math child is one entry, and the NAMES-1.7 example is 3, 4", async () => {
        const { textOf, component, diagnostics } = await load(`
    <p name="p"><list name="l"><math>3</math><math simplify>$l[1]+1</math></list></p>
    <p name="n">$l.numItems</p>
    <p name="t"><list name="tl"><math>(1, 2)</math><math>[0, 1)</math><math>f(x, y)</math><math>{1, 2}</math></list></p>
    <p name="tn">$tl.numItems</p>
    <p name="ps"><list name="ls"><sequence length="2"/><math>3</math><math simplify>$ls[3]+1</math></list></p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("p")).eq("3, 4");
        // placed after the sequence's two entries (the changeset's example)
        expect(await textOf("ps")).eq("1, 2, 3, 4");
        expect(await textOf("n")).eq("2");
        expect((await component("l")).componentType).eq("mathList");
        // commas inside brackets are one value each
        expect(await textOf("tn")).eq("4");
    });

    it("a math written with commas in a list is an error, suggesting the items be written in the list", async () => {
        for (const tag of ["list", "mathList", "numberList"]) {
            const { diagnostics } = await load(
                `<${tag} name="l"><math>1, 2</math></${tag}><p name="q">rest</p>`,
            );
            expect(codes(diagnostics.errors), tag).eqls(["doenet-e0098"]);
            // a typed list tag is a `<list>`, which the message names
            expect(diagnostics.errors[0].message, tag).toContain(
                "`<list>1, 2</list>`",
            );
        }
        // with a reference among the items, and beside other children
        const { textOf, diagnostics } = await load(`
    <math name="a">x</math>
    <list name="l">7 <math>$a, 2</math></list><p name="q">rest</p>
    `);
        expect(codes(diagnostics.errors)).eqls(["doenet-e0098"]);
        expect(diagnostics.errors[0].message).toContain("`<list>$a, 2</list>`");
        expect(await textOf("q")).eq("rest");
    });

    // A math is one value everywhere (LISTS-1.7, #2709 item 1): a `<math>`
    // written with commas outside a list is the error too. A list's own text
    // is split at its commas.
    it("a math written with commas outside a list is an error too; a list's own text is not", async () => {
        const { textOf, diagnostics } = await load(`
    <p name="p"><list name="l">1, 2</list></p>
    <p name="pn">$l.numItems</p>
    <p name="m"><math name="m">1, 2</math></p>
    `);
        expect(codes(diagnostics.errors)).eqls(["doenet-e0098"]);
        expect(diagnostics.errors[0].message).toContain("`<list>1, 2</list>`");
        expect(await textOf("p")).eq("1, 2");
        expect(await textOf("pn")).eq("2");
    });

    // #2709 item 4: before a comma in a math was an error, a list holding a
    // reference to a math holding `2, 3` showed four items and had three.
    // The math is the error now, and the list shows what it has.
    it("a list holding a reference to a math written with commas shows its own count", async () => {
        const { textOf, diagnostics } = await load(`
    <math name="m">2, 3</math>
    <p name="p"><list name="l">1 $m 4</list></p>
    <p name="n">$l.numItems</p>
    `);
        expect(codes(diagnostics.errors)).eqls(["doenet-e0098"]);
        expect(await textOf("p")).eq("1, ＿, 4");
        expect(await textOf("n")).eq("3");
    });

    // The blanks between references separate entries, as in a typed list.
    it("references separated by spaces are separate entries", async () => {
        const { textOf, diagnostics } = await load(`
    <math name="k">2</math>
    <p name="p"><list name="l">$k $k</list></p>
    <p name="n">$l.numItems</p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("p")).eq("2, 2");
        expect(await textOf("n")).eq("2");
    });

    // A math whose value is a list only when the document runs (an operator
    // that computes one) is one entry, for now (option D). A written
    // `<math>` can't hold one (`doenet-e0098`), nor can a plain `<mathInput>`.
    it("a math whose value is a list at run time is one entry", async () => {
        const { core, resolvePathToNodeIdx, textOf, diagnostics } = await load(`
    <convertSetToList name="m">{2, 3}</convertSetToList>
    <mathInput name="mi" prefill="5"/>
    <p name="p"><list name="l">1 $m $mi</list></p>
    <p name="n">$l.numItems</p>
    <p name="p2">$l[2]</p>
    <p name="p3">$l[3]</p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("n")).eq("3");
        expect(await textOf("p2")).eq("2, 3");
        await updateMathInputValue({
            latex: "7,8",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        // a plain `<mathInput>` takes one value, so a list typed in it is
        // refused (LISTS-1.7): the input is blank
        expect(await textOf("n")).eq("3");
        expect(await textOf("p3")).eq("＿");
        expect(await textOf("p")).eq("1, 2, 3, ＿");
    });

    // LISTS-1.8: every `<list>` takes `asList`. Its default is set
    // by kind: commas between inline items, none for content. Written
    // `false`, a list of values shows its entries one after another, as a
    // `<group>` does; the typed tags take it too.
    it("asList is taken by every list, its default set by kind", async () => {
        const { textOf, component, diagnostics } = await load(`
    <p name="p1"><list name="l1" asList="false">1 2 3</list></p>
    <p name="p2"><list name="l2" type="text" asList="false">a b</list></p>
    <p name="p3"><list name="l3" asList="false"><number>1</number><number>2</number></list></p>
    <p name="p4"><list name="l4" asList="false"><point>(1,2)</point><point>(3,4)</point></list></p>
    <p name="p5"><mathList name="l5" asList="false">x y</mathList></p>
    <p name="p6"><list name="l6">1 2 3</list></p>
    <p name="p7"><list name="l7" asList><p>one</p><p>two</p></list></p>
    <p name="p8"><list name="l8"><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list></p>
    <p name="p9"><list name="l9" asList><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list></p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("p1")).eq("123");
        expect(await textOf("p2")).eq("ab");
        expect(await textOf("p3")).eq("12");
        expect(await textOf("p4")).eq("(1, 2)(3, 4)");
        expect(await textOf("p5")).eq("xy");
        expect(await textOf("p6")).eq("1, 2, 3");
        expect((await component("l1")).stateValues.asList).eq(false);
        expect((await component("l6")).stateValues.asList).eq(true);
        // content written with `asList` keeps what is written
        expect((await component("l7")).stateValues.asList).eq(true);
        // groups of several are content: commas only when asked
        expect(await textOf("p8")).eq("1234");
        expect(await textOf("p9")).eq("12, 34");
    });

    // LISTS-1.7: `$$f($l)` of a real list (a `<list>` or a typed list) gives its
    // items as the arguments, as `<evaluate input="$l">` reads them. A math
    // holding a list (computed: a written one is `doenet-e0098`) is one
    // argument (a math is one value).
    it("a list given to a function call gives its items as the arguments", async () => {
        const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="g">x^2</function>
    <list name="l">2 5</list>
    <mathList name="ml">2 5</mathList>
    <numberList name="nl">2 5</numberList>
    <list name="one">3</list>
    <convertSetToList name="m">{2, 5}</convertSetToList>
    <p name="p1">$$f($l)</p>
    <p name="p2">$$f($ml)</p>
    <p name="p3">$$f($nl)</p>
    <p name="p4">$$f( $l )</p>
    <p name="p5">$$f($one, 1)</p>
    <p name="p6">$$f($l[1], 3)</p>
    <p name="p7">$$f($m)</p>
    <p name="p8"><evaluate function="$f" input="$l"/></p>
    <p name="g1">$$g($l)</p>
    <p name="g2">$$g(2, 5)</p>
    <p name="g3"><evaluate function="$g" input="$l"/></p>
    <p name="g4">$$g($one)</p>
    `);
        expect(diagnostics.errors).eqls([]);
        for (const name of ["p1", "p2", "p3", "p4", "p8"]) {
            expect(await textOf(name), name).eq("7");
        }
        expect(await textOf("p5")).eq("4");
        expect(await textOf("p6")).eq("5");
        // a math is one argument, at which a function of two variables has
        // no value
        expect(await textOf("p7")).eq("＿");
        // a function of one variable given a list of two has no value, as
        // when given two arguments, or the list by \`<evaluate input>\`
        for (const name of ["g1", "g2", "g3"]) {
            expect(await textOf(name), name).eq("＿");
        }
        expect(await textOf("g4")).eq("9");
    });

    // LISTS-1.7 for a property: one holding several values (`$P.xs`) is a list
    // (LISTS-1.8), so its items are the arguments, wherever it is
    // among them. A property of one value (`$P.x`, `$P.xs[1]`) is one.
    it("a property holding a list given to a function call gives its items as the arguments", async () => {
        const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="h" variables="x y z">x+2y+3z</function>
    <function name="g">x^2</function>
    <point name="P">(2,5)</point>
    <p name="p1">$$f($P.xs)</p>
    <p name="p2">$$f( $Q.xs )</p>
    <p name="p3"><evaluate function="$f" input="$P.xs"/></p>
    <p name="p4">$$h($P.xs, 1)</p>
    <p name="p5">$$h(1, $P.xs)</p>
    <p name="p6">$$f($P.x, 1)</p>
    <p name="p7">$$f($P.xs[2], 1)</p>
    <p name="p8">$$f($P.x)</p>
    <p name="p9">$$g($P.xs)</p>
    <point name="Q">(1,3)</point>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("p1")).eq("7");
        // a point written after the call
        expect(await textOf("p2")).eq("4");
        expect(await textOf("p3")).eq("7");
        expect(await textOf("p4")).eq("15");
        expect(await textOf("p5")).eq("20");
        expect(await textOf("p6")).eq("3");
        expect(await textOf("p7")).eq("6");
        // one value, one argument, where the function takes two
        expect(await textOf("p8")).eq("＿");
        // two arguments, where the function takes one
        expect(await textOf("p9")).eq("＿");
    });

    // LISTS-1.7 for what else is many things (LISTS-1.3): a sequence, a collect, a
    // sort, a shuffle, a repeat and a chooser of several are lists, so their
    // items are the arguments. A group is a wrapper (LISTS-2.4), one argument.
    it(
        "a sequence, a collect, a sort, a shuffle, a repeat or a select of several given to a function call gives its items",
        { tags: principle("LISTS-1.3", "LISTS-2.4") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+10y</function>
    <sequence name="s" from="2" to="3"/>
    <group name="g"><math>2</math><math>3</math></group>
    <collect name="c" from="$g" componentType="math"/>
    <sort name="so">3 2</sort>
    <shuffle name="sh"><math>4</math><math>4</math></shuffle>
    <repeat name="r" for="2 3" valueName="v"><math>$v</math></repeat>
    <select name="sel" numToSelect="2"><option><math>4</math></option><option><math>4</math></option></select>
    <p name="p1">$$f($s)</p>
    <p name="p2">$$f($c)</p>
    <p name="p3">$$f($so)</p>
    <p name="p4">$$f($sh)</p>
    <p name="p5">$$f($r)</p>
    <p name="p6">$$f($sel)</p>
    <p name="p7">$$f($g)</p>
    <p name="p8"><evaluate function="$f" input="$s"/></p>
    `);
            expect(diagnostics.errors).eqls([]);
            for (const name of ["p1", "p2", "p3", "p5", "p8"]) {
                expect(await textOf(name), name).eq("32");
            }
            expect(await textOf("p4")).eq("44");
            expect(await textOf("p6")).eq("44");
            expect(await textOf("p7")).eq("＿");
        },
    );

    // R4 (DIAGNOSTICS-1.1, DIAGNOSTICS-2.7): the load check reads the counts the DoenetML
    // decides, so an entry reading another after a nested list, a sequence,
    // a repeat or a reference to a list is not a false `e0005`.
    it(
        "an entry after a child whose count is written reads the entry it names, not itself",
        { tags: principle("DIAGNOSTICS-1.1") },
        async () => {
            for (const [tag, inner] of [
                ["list", "math"],
                ["mathList", "math"],
                ["numberList", "number"],
            ]) {
                const { textOf, diagnostics } = await load(`
    <p name="p"><${tag} name="l">1 <${tag}>5 6</${tag}> <${inner}${inner === "math" ? " simplify" : ""}>$l[3]+10</${inner}></${tag}></p>
    `);
                expect(diagnostics.errors, tag).eqls([]);
                expect(await textOf("p"), tag).eq("1, 5, 6, 16");
            }
            const { textOf, diagnostics } = await load(`
    <list name="k">7 8</list>
    <p name="p1"><list name="l1">1 <sequence length="2"/> <math simplify>$l1[3]+10</math></list></p>
    <p name="p2"><list name="l2">1 <sequence from="4" to="6"/> <math simplify>$l2[4]+10</math></list></p>
    <p name="p3"><list name="l3">1 <repeat for="3 4" valueName="v"><math simplify>$v+1</math></repeat> <math simplify>$l3[3]+10</math></list></p>
    <p name="p4"><list name="l4">1 $k <math simplify>$l4[3]+10</math></list></p>
    <p name="p5"><list name="l5">1 <repeat for="$k" valueName="v"><math>$v</math></repeat> <math simplify>$l5[3]+10</math></list></p>
    <p name="p6"><list name="l6">1 <list>5 <math simplify>$l6[1]+1</math></list> <math simplify>$l6[3]+10</math></list></p>
    `);
            expect(diagnostics.errors).eqls([]);
            expect(await textOf("p1")).eq("1, 1, 2, 12");
            expect(await textOf("p2")).eq("1, 4, 5, 6, 16");
            expect(await textOf("p3")).eq("1, 4, 5, 15");
            expect(await textOf("p4")).eq("1, 7, 8, 18");
            expect(await textOf("p5")).eq("1, 7, 8, 18");
            expect(await textOf("p6")).eq("1, 5, 2, 12");
        },
    );

    // A count the DoenetML leaves open (`length="$n"`) is left to the run
    // time: the entry after it is the one named only for some counts.
    it("an entry after a child whose count is a value is left to the run time", async () => {
        const { textOf, diagnostics } = await load(`
    <number name="n">2</number>
    <p name="p"><list name="l">1 <sequence length="$n"/> <math simplify>$l[3]+10</math></list></p>
    `);
        expect(diagnostics.errors).eqls([]);
        expect(await textOf("p")).eq("1, 1, 2, 12");
    });

    it("real cycles among a list's entries are still e0005 at load", async () => {
        for (const doenetML of [
            // two entries reading each other
            `<list name="l"><math>$l[2]+1</math> <math>$l[1]+1</math></list>`,
            // a sequence whose length reads an entry before it: the list's
            // size reads the sequence's length
            `<list name="l">1 <sequence length="$l[1]"/></list>`,
            // a sequence whose length reads an entry it places
            `<list name="l"><sequence length="$l[3]"/> 1 2 3</list>`,
            // a repeat over the list holding it
            `<list name="l">1 <repeat for="$l" valueName="v"><math>$v</math></repeat></list>`,
        ]) {
            const { diagnostics } = await load(doenetML);
            expect(codes(diagnostics.errors), doenetML).toContain(
                "doenet-e0005",
            );
        }
    });
});
