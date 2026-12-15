import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { updateMathInputValue, updateValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * `<updateValue>` sets a list as a whole (ACTIONS-1.4, Doenet/DoenetML#2689):
 *
 * - a list target (`$l`) is the list itself, and `newValue` is read as a
 *   list of its entry type, split and flattened as the list's own content is
 *   (`"1 3"` and `"1, 3"` are two entries, `"$l 4"` appends 4);
 * - its count changes when its entries are its own (literal pieces, or
 *   none), kept through a reload;
 * - when they come from elsewhere (references, components written in it, a
 *   property), the same count is written through each, and another count is
 *   refused with `doenet-w0223` naming them; a `<sequence>`, `<collect>`,
 *   `<sort>`, `<shuffle>` or fixed list takes none, and more than
 *   `maxNumber` is refused;
 * - a list whose whole content is one list passes the write to it;
 * - one entry (`$l[2]`) is still one target.
 */
describe("updateValue sets a list as a whole @group1", async () => {
    async function load(doenetML: string, initialState?: any) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        async function sv(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        const text = async (name: string) => (await sv(name)).text;
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = () =>
            besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter(
                    (diagnostic: any) => diagnostic.type !== "accessibility",
                )
                .map((diagnostic: any) => ({
                    type: diagnostic.type,
                    code: diagnostic.code,
                }));
        const messages = (code: string) =>
            core
                .core!.diagnostics.filter(
                    (diagnostic: any) => diagnostic.code === code,
                )
                .map((diagnostic: any) => diagnostic.message);
        async function click(name: string) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function reload() {
            await core.saveImmediately();
            return await load(doenetML, scoreState.state);
        }
        return {
            core,
            sv,
            text,
            diagnostics,
            messages,
            click,
            type,
            reload,
        };
    }

    /** The buttons of the issue, on the list `name`. */
    function buttons(name: string) {
        return `
    <updateValue name="${name}One" target="$${name}" newValue="1" />
    <updateValue name="${name}Comma" target="$${name}" newValue="1,2" />
    <updateValue name="${name}Space" target="$${name}" newValue="1 3" />
    <updateValue name="${name}AddComma" target="$${name}" newValue="$${name}, 3" />
    <updateValue name="${name}AddSpace" target="$${name}" newValue="$${name} 4" />
    <p name="${name}Text">$${name}</p>
    <p name="${name}Count">$${name}.numItems</p>
    `;
    }

    for (const [description, list] of [
        ["an empty list", `<numberList name="myList"></numberList>`],
        [
            "a list of written entries",
            `<numberList name="myList">5 6</numberList>`,
        ],
        ["an empty <list>", `<list name="myList" type="number"/>`],
    ]) {
        it(
            `every button on ${description}, live and after a reload`,
            { tags: principle("ACTIONS-1.4") },
            async () => {
                const doenetML = list + buttons("myList");
                let loaded = await load(doenetML);
                const before = await loaded.text("myListText");

                // `$myList, 3` appends 3; an empty list contributes nothing
                await loaded.click("myListAddComma");
                expect(await loaded.text("myListText")).eq(
                    before === "" ? "3" : `${before}, 3`,
                );
                await loaded.click("myListOne");
                expect(await loaded.text("myListText")).eq("1");
                expect(await loaded.text("myListCount")).eq("1");
                await loaded.click("myListComma");
                expect(await loaded.text("myListText")).eq("1, 2");
                await loaded.click("myListSpace");
                expect(await loaded.text("myListText")).eq("1, 3");
                await loaded.click("myListAddComma");
                expect(await loaded.text("myListText")).eq("1, 3, 3");
                await loaded.click("myListAddSpace");
                expect(await loaded.text("myListText")).eq("1, 3, 3, 4");
                expect(await loaded.text("myListCount")).eq("4");
                expect(loaded.diagnostics()).eqls([]);

                // kept through a reload, and still takes another count after it
                loaded = await loaded.reload();
                expect(await loaded.text("myListText")).eq("1, 3, 3, 4");
                expect(await loaded.text("myListCount")).eq("4");
                await loaded.click("myListAddSpace");
                expect(await loaded.text("myListText")).eq("1, 3, 3, 4, 4");
                await loaded.click("myListOne");
                expect(await loaded.text("myListText")).eq("1");
                loaded = await loaded.reload();
                expect(await loaded.text("myListText")).eq("1");
                expect(loaded.diagnostics()).eqls([]);
            },
        );
    }

    it(
        "the first click appending to an empty list gives one entry",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { text, click, diagnostics } = await load(
                `<numberList name="myList"/>` + buttons("myList"),
            );
            await click("myListAddSpace");
            expect(await text("myListText")).eq("4");
            await click("myListAddSpace");
            expect(await text("myListText")).eq("4, 4");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "entries from references: the same count writes back, another is refused with a warning",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const doenetML = `
    <math name="a">1</math>
    <math name="b">2</math>
    <list name="refs">$a $b</list>
    <list name="mix">1 $a</list>
    <mathList name="written"><math name="c">1</math><math>2</math></mathList>
    <point name="P">(6, 7)</point>
    <list name="xs">$P.xs</list>
    <p name="pP">$P</p>
    <updateValue name="refsSame" target="$refs" newValue="x y" />
    <updateValue name="refsMore" target="$refs" newValue="$refs, 3" />
    <updateValue name="mixSame" target="$mix" newValue="5, z" />
    <updateValue name="mixFewer" target="$mix" newValue="5" />
    <updateValue name="writtenSame" target="$written" newValue="8 9" />
    <updateValue name="writtenMore" target="$written" newValue="8 9 10" />
    <updateValue name="xsSame" target="$xs" newValue="3 4" />
    <updateValue name="xsMore" target="$xs" newValue="3 4 5" />
    <p name="prefs">$refs</p>
    <p name="pmix">$mix</p>
    <p name="pwritten">$written</p>
    <p name="pxs">$xs</p>
    `;
            let loaded = await load(doenetML);

            await loaded.click("refsSame");
            expect(await loaded.text("a")).eq("x");
            expect(await loaded.text("b")).eq("y");
            expect(await loaded.text("prefs")).eq("x, y");
            await loaded.click("mixSame");
            expect(await loaded.text("pmix")).eq("5, z");
            expect(await loaded.text("a")).eq("z");
            await loaded.click("writtenSame");
            expect(await loaded.text("pwritten")).eq("8, 9");
            expect(await loaded.text("c")).eq("8");
            await loaded.click("xsSame");
            expect(await loaded.text("pP")).eq("(3, 4)");
            expect(loaded.diagnostics()).eqls([]);

            // another count is refused, and the list is unchanged
            await loaded.click("refsMore");
            expect(await loaded.text("prefs")).eq("z, y");
            await loaded.click("mixFewer");
            expect(await loaded.text("pmix")).eq("5, z");
            await loaded.click("writtenMore");
            expect(await loaded.text("pwritten")).eq("8, 9");
            await loaded.click("xsMore");
            expect(await loaded.text("pxs")).eq("3, 4");
            expect(loaded.diagnostics()).eqls([
                // `$refs, 3` holds a reference, so its count can change: an info
                { type: "info", code: "doenet-w0223" },
                { type: "warning", code: "doenet-w0223" },
                { type: "warning", code: "doenet-w0223" },
                { type: "warning", code: "doenet-w0223" },
            ]);
            const advice =
                'Give the new value that many entries, or, to add entries, write a list of its own in it (`<list name="more"/>`) and set that list.';
            expect(loaded.messages("doenet-w0223")).eqls([
                `This \`<updateValue>\` can't set \`$refs\`: its entries come from \`$a\` and \`$b\`, so it can't change how many it has (2), and the new value has 3. ${advice}`,
                `This \`<updateValue>\` can't set \`$mix\`: its entries come from \`$a\`, so it can't change how many it has (2), and the new value has 1. ${advice}`,
                `This \`<updateValue>\` can't set \`$written\`: its entries come from \`$c\` and \`<math>\`, so it can't change how many it has (2), and the new value has 3. ${advice}`,
                `This \`<updateValue>\` can't set \`$xs\`: its entries come from \`$P.xs\`, so it can't change how many it has (2), and the new value has 3. ${advice}`,
            ]);

            // what was written back is kept through a reload
            loaded = await loaded.reload();
            expect(await loaded.text("prefs")).eq("z, y");
            expect(await loaded.text("pwritten")).eq("8, 9");
            expect(await loaded.text("pxs")).eq("3, 4");
        },
    );

    it(
        "a list whose whole content is one list passes the write to it",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const doenetML = `
    <mathList name="ml">1 2</mathList>
    <list name="ext" extend="$ml" />
    <mathList name="ml2">1 2</mathList>
    <list name="inside">$ml2</list>
    <updateValue name="extMore" target="$ext" newValue="3 4 5" />
    <updateValue name="insideOne" target="$inside" newValue="6" />
    <p name="pml">$ml</p>
    <p name="pext">$ext</p>
    <p name="pml2">$ml2</p>
    <p name="pinside">$inside</p>
    `;
            let loaded = await load(doenetML);
            await loaded.click("extMore");
            expect(await loaded.text("pml")).eq("3, 4, 5");
            expect(await loaded.text("pext")).eq("3, 4, 5");
            await loaded.click("insideOne");
            expect(await loaded.text("pml2")).eq("6");
            expect(await loaded.text("pinside")).eq("6");
            expect(loaded.diagnostics()).eqls([]);

            loaded = await loaded.reload();
            expect(await loaded.text("pext")).eq("3, 4, 5");
            expect(await loaded.text("pinside")).eq("6");
        },
    );

    it(
        "a sequence, a collect, a sort, a shuffle and a fixed list take no write, with a warning",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { text, click, diagnostics, messages } = await load(`
    <sequence name="s" length="2" />
    <group name="g"><math>1</math><math>2</math></group>
    <collect name="c" componentType="math" from="$g" />
    <sort name="so">3 1</sort>
    <shuffle name="sh">5</shuffle>
    <mathList name="f" fixed>3 4</mathList>
    <list name="ls">$s</list>
    <updateValue name="us" target="$s" newValue="7 8" />
    <updateValue name="uc" target="$c" newValue="7 8" />
    <updateValue name="uso" target="$so" newValue="7 8" />
    <updateValue name="ush" target="$sh" newValue="7" />
    <updateValue name="uf" target="$f" newValue="7 8" />
    <updateValue name="uls" target="$ls" newValue="7 8 9" />
    <p name="ps">$s</p>
    <p name="pc">$c</p>
    <p name="pso">$so</p>
    <p name="psh">$sh</p>
    <p name="pf">$f</p>
    <p name="pls">$ls</p>
    `);
            for (const name of ["us", "uc", "uso", "ush", "uf", "uls"]) {
                await click(name);
            }
            expect(await text("ps")).eq("1, 2");
            expect(await text("pc")).eq("1, 2");
            expect(await text("pso")).eq("1, 3");
            expect(await text("psh")).eq("5");
            expect(await text("pf")).eq("3, 4");
            expect(await text("pls")).eq("1, 2");
            expect(diagnostics()).eqls(
                Array(6).fill({ type: "warning", code: "doenet-w0223" }),
            );
            const computed =
                "its entries are computed from other values, as a `<sequence>`, `<collect>`, `<sort>` or `<shuffle>` computes them, so it takes no new value.";
            expect(messages("doenet-w0223")).eqls([
                `This \`<updateValue>\` can't set \`$s\`: ${computed}`,
                `This \`<updateValue>\` can't set \`$c\`: ${computed}`,
                `This \`<updateValue>\` can't set \`$so\`: ${computed}`,
                `This \`<updateValue>\` can't set \`$sh\`: ${computed}`,
                "This `<updateValue>` can't set `$f`: it is fixed.",
                `This \`<updateValue>\` can't set \`$ls\`: ${computed}`,
            ]);
        },
    );

    it(
        "more entries than maxNumber are refused, with a warning",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { text, click, diagnostics, messages } = await load(`
    <numberList name="m" maxNumber="2">5 6</numberList>
    <updateValue name="three" target="$m" newValue="7 8 9" />
    <updateValue name="one" target="$m" newValue="7" />
    <p name="pm">$m</p>
    `);
            await click("three");
            expect(await text("pm")).eq("5, 6");
            await click("one");
            expect(await text("pm")).eq("7");
            expect(diagnostics()).eqls([
                { type: "warning", code: "doenet-w0223" },
            ]);
            expect(messages("doenet-w0223")).eqls([
                "This `<updateValue>` can't set `$m`: it holds at most 2 entries (`maxNumber`), and the new value has 3.",
            ]);
        },
    );

    it(
        "an entry that can't be written refuses the whole write, never half of it, also from a bound mathInput list",
        { tags: principle("INTERACTION-1.7", "ACTIONS-1.4") },
        async () => {
            const { text, click, type, diagnostics, messages } = await load(`
    <math name="a">1</math>
    <math name="b" fixed>2</math>
    <sequence name="s" from="5" to="5" />
    <sequence name="sw" from="5" to="5" fixed="false" />
    <point name="P">(1, 2)</point>
    <point name="Q" fixLocation>(3, 4)</point>
    <math name="c" fixLocation>3</math>
    <list name="lb">$a $b</list>
    <list name="ls">$a $s</list>
    <list name="lsw">$a $sw</list>
    <list name="lit">1 $b</list>
    <pointList name="pl">$P $Q</pointList>
    <list name="lc">$a $c</list>
    <updateValue name="ub" target="$lb" newValue="8 9" />
    <updateValue name="us" target="$ls" newValue="8 9" />
    <updateValue name="usw" target="$lsw" newValue="8 9" />
    <updateValue name="ulit" target="$lit" newValue="8 9" />
    <updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)" />
    <updateValue name="ulc" target="$lc" newValue="6 7" />
    <mathInput list name="mib">$lb</mathInput>
    <p name="plb">$lb</p>
    <p name="pls">$ls</p>
    <p name="plsw">$lsw</p>
    <p name="plit">$lit</p>
    <p name="ppl">$pl</p>
    <p name="plc">$lc</p>
    `);
            for (const name of ["ub", "us", "ulit", "upl"]) {
                await click(name);
            }
            // nothing written, `$a` included
            expect(await text("plb")).eq("1, 2");
            expect(await text("pls")).eq("1, 5");
            expect(await text("plit")).eq("1, 2");
            expect(await text("ppl")).eq("(1, 2), (3, 4)");
            expect(await text("a")).eq("1");
            const entryFixed =
                "some of its entries come from a component that is fixed or fixed in place (`fixLocation`), or from a `<sequence>`, and can't be written, so none of them are.";
            expect(diagnostics()).eqls(
                Array(4).fill({ type: "warning", code: "doenet-w0223" }),
            );
            expect(messages("doenet-w0223")).eqls([
                `This \`<updateValue>\` can't set \`$lb\`: ${entryFixed}`,
                `This \`<updateValue>\` can't set \`$ls\`: ${entryFixed}`,
                `This \`<updateValue>\` can't set \`$lit\`: ${entryFixed}`,
                `This \`<updateValue>\` can't set \`$pl\`: ${entryFixed}`,
            ]);

            // the bound input snaps back, with no diagnostic (INTERACTION-1.7)
            await type("mib", "11, 12");
            expect(await text("plb")).eq("1, 2");
            expect(await text("a")).eq("1");
            expect(diagnostics().length).eq(4);

            // a sequence written `fixed="false"` takes it, and a value's
            // `fixLocation` keeps where it is drawn, not its value
            await click("usw");
            expect(await text("plsw")).eq("8, 9");
            await click("ulc");
            expect(await text("plc")).eq("6, 7");
            expect(diagnostics().length).eq(4);
        },
    );

    it("a list showing a fixed list says so, not that it is fixed itself", async () => {
        const { click, messages } = await load(`
    <numberList name="inner" fixed>1 2</numberList>
    <numberList name="outer">$inner</numberList>
    <updateValue name="u" target="$outer" newValue="8 9" />
    `);
        await click("u");
        expect(messages("doenet-w0223")).eqls([
            "This `<updateValue>` can't set `$outer`: its content is another list, which is fixed.",
        ]);
    });

    it("the warning says entry, not entries, for one", async () => {
        const { click, messages } = await load(`
    <numberList name="m" maxNumber="1" />
    <math name="a">1</math>
    <list name="l">$a</list>
    <updateValue name="two" target="$m" newValue="7 8" />
    <updateValue name="lTwo" target="$l" newValue="7 8" />
    `);
        await click("two");
        await click("lTwo");
        expect(messages("doenet-w0223")).eqls([
            "This `<updateValue>` can't set `$m`: it holds at most 1 entry (`maxNumber`), and the new value has 2.",
            "This `<updateValue>` can't set `$l`: its entries come from `$a`, so it can't change how many it has (1), and the new value has 2. Give the new value that many entries, or, to add entries, write a list of its own in it (`<list name=\"more\"/>`) and set that list.",
        ]);
    });

    it("each type of list reads newValue as a list of its entries", async () => {
        const doenetML = `
    <mathList name="ml" />
    <textList name="tl" />
    <list name="lt" type="text" />
    <booleanList name="bl" />
    <pointList name="pl" />
    <updateValue name="uml" target="$ml" newValue="x+1, y" />
    <updateValue name="utl" target="$tl" newValue="hello, there friend" />
    <updateValue name="ult" target="$lt" newValue="a b" />
    <updateValue name="ubl" target="$bl" newValue="true false true" />
    <updateValue name="upl" target="$pl" newValue="(1,2) (3,4)" />
    <p name="pml">$ml</p>
    <p name="ptl">$tl</p>
    <p name="nlt">$lt.numItems</p>
    <p name="plt">$lt</p>
    <p name="pbl">$bl</p>
    <p name="ppl">$pl</p>
    <p name="npl">$pl.numItems</p>
    <p name="ppl2">$pl[2].x</p>
    `;
        let loaded = await load(doenetML);
        for (const name of ["uml", "utl", "ult", "ubl", "upl"]) {
            await loaded.click(name);
        }
        const check = async () => {
            expect(await loaded.text("pml")).eq("x + 1, y");
            expect(await loaded.text("ptl")).eq("hello, there friend");
            expect(await loaded.text("plt")).eq("a, b");
            expect(await loaded.text("nlt")).eq("2");
            expect(await loaded.text("pbl")).eq("true, false, true");
            expect(await loaded.text("ppl")).eq("(1, 2), (3, 4)");
            expect(await loaded.text("npl")).eq("2");
            expect(await loaded.text("ppl2")).eq("3");
        };
        await check();
        expect(loaded.diagnostics()).eqls([]);
        loaded = await loaded.reload();
        await check();
        expect(loaded.diagnostics()).eqls([]);
    });

    it(
        "to append to a list of references, target a list of its own written in it, untyped (ACTIONS-1.4's idiom)",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            // the empty `<list>` takes the type of the list it is written in
            // (LISTS-1.8, #2735)
            const doenetML = `
    <text name="a">x</text>
    <text name="b">y</text>
    <list name="l">$a $b <list name="l2"/></list>
    <updateValue name="add" target="$l2" newValue="$l2 z" />
    <p name="pl">$l</p>
    `;
            let loaded = await load(doenetML);
            await loaded.click("add");
            expect(await loaded.text("pl")).eq("x, y, z");
            await loaded.click("add");
            expect(await loaded.text("pl")).eq("x, y, z, z");
            expect(loaded.diagnostics()).eqls([]);
            loaded = await loaded.reload();
            expect(await loaded.text("pl")).eq("x, y, z, z");
        },
    );

    it(
        "to append to a list of references, target a list of its own written in it, with type",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const doenetML = `
    <text name="a">x</text>
    <text name="b">y</text>
    <list name="l" type="text">$a $b <list name="l2" type="text"/></list>
    <updateValue name="add" target="$l2" newValue="$l2 z" />
    <p name="pl">$l</p>
    `;
            let loaded = await load(doenetML);
            await loaded.click("add");
            expect(await loaded.text("pl")).eq("x, y, z");
            await loaded.click("add");
            expect(await loaded.text("pl")).eq("x, y, z, z");
            expect(loaded.diagnostics()).eqls([]);
            loaded = await loaded.reload();
            expect(await loaded.text("pl")).eq("x, y, z, z");
        },
    );

    it(
        "the examples of the reference page: append, clear, and append through a list of its own",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { text, click, diagnostics } = await load(`
    <numberList name="scores"/>
    <updateValue name="add" target="$scores" newValue="$scores 5" />
    <updateValue name="first" target="$scores[1]" newValue="$scores[1] + 1" />
    <updateValue name="clear" target="$scores" newValue="" />
    <p name="p">$scores</p>
    <math name="a">1</math>
    <math name="b">2</math>
    <list name="l">$a $b <list name="more"/></list>
    <updateValue name="addMore" target="$more" newValue="$more 5" />
    <p name="pl">$l</p>
    `);
            await click("add");
            await click("add");
            await click("first");
            expect(await text("p")).eq("6, 5");
            await click("clear");
            expect(await text("p")).eq("");
            await click("addMore");
            expect(await text("pl")).eq("1, 2, 5");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "an index past the end of what the target has now changes nothing, and says so",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // ACTIONS-1.3: never silent. An info, since a list a reader can set
            // (here, as a whole) can come to have the entry (DIAGNOSTICS-2.2).
            const { text, click, diagnostics } = await load(`
    <numberList name="scores"/>
    <updateValue name="add" target="$scores" newValue="$scores 5" />
    <updateValue name="first" target="$scores[1]" newValue="$scores[1] + 1" />
    <numberList name="two">1 2</numberList>
    <updateValue name="third" target="$two[3]" newValue="7" />
    <point name="P">(1, 2)</point>
    <updateValue name="pz" target="$P.xs[3]" newValue="7" />
    <p name="p">$scores</p>
    <p name="ptwo">$two</p>
    <p name="pP">$P</p>
    `);
            await click("first");
            expect(await text("p")).eq("");
            await click("third");
            expect(await text("ptwo")).eq("1, 2");
            await click("pz");
            expect(await text("pP")).eq("(1, 2)");
            expect(diagnostics()).eqls(
                Array(3).fill({ type: "info", code: "doenet-w0043" }),
            );

            // once the entry is there, it is set
            await click("add");
            await click("first");
            expect(await text("p")).eq("6");
            expect(diagnostics().length).eq(3);
        },
    );

    it(
        "a refusal for a fixed that comes from a value is an info",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // DIAGNOSTICS-2.2: `fixed="$bi"` is decided by the input, not the DoenetML;
            // the same written `fixed` is a warning (above)
            const { click, diagnostics } = await load(`
    <booleanInput name="bi" prefill="true" />
    <numberList name="l1" fixed="$bi">1 2</numberList>
    <math name="a">1</math>
    <math name="b" fixed="$bi">2</math>
    <list name="l2">$a $b</list>
    <group fixed="$bi"><numberList name="l3">1 2</numberList></group>
    <numberList name="inner" fixed="$bi">1 2</numberList>
    <numberList name="l4">$inner</numberList>
    <point name="Q" fixLocation="$bi">(1, 2)</point>
    <pointList name="l5">(3, 4) $Q</pointList>
    <numberList name="w" fixed>1 2</numberList>
    <group fixed="$bi"><numberList name="w2" fixed="true">1 2</numberList></group>
    <pointList name="w3" fixed>(3, 4) $Q</pointList>
    <math name="c" fixed>1</math>
    <math name="d" fixed="$bi2">2</math>
    <booleanInput name="bi2" />
    <list name="w4">$c $d</list>
    <updateValue name="u1" target="$l1" newValue="5 6" />
    <updateValue name="u2" target="$l2" newValue="5 6" />
    <updateValue name="u3" target="$l3" newValue="5 6" />
    <updateValue name="u4" target="$l4" newValue="5 6" />
    <updateValue name="u5" target="$l5" newValue="(5, 6) (7, 8)" />
    <updateValue name="uw" target="$w" newValue="5 6" />
    <updateValue name="uw2" target="$w2" newValue="5 6" />
    <updateValue name="uw3" target="$w3" newValue="(5, 6) (7, 8)" />
    <updateValue name="uw4" target="$w4" newValue="5 6" />
    `);
            for (const name of ["u1", "u2", "u3", "u4", "u5"]) {
                await click(name);
            }
            // what refuses is written `fixed`, though something else nearby is
            // fixed by a value: a list's own `fixed` decides over what it sits
            // in, a list's `fixed` over its entries, and an entry fixed by a
            // value that is false now (`d`) fixes nothing
            for (const name of ["uw", "uw2", "uw3", "uw4"]) {
                await click(name);
            }
            expect(diagnostics()).eqls([
                ...Array(5).fill({ type: "info", code: "doenet-w0223" }),
                ...Array(4).fill({ type: "warning", code: "doenet-w0223" }),
            ]);
        },
    );

    it("a bound mathInput list follows the update", async () => {
        const { text, sv, click, type, diagnostics } = await load(`
    <numberList name="myList" />
    <mathInput list name="mi">$myList</mathInput>
    <updateValue name="set" target="$myList" newValue="1 2 3" />
    <updateValue name="add" target="$myList" newValue="$myList 4" />
    <p name="p">$myList</p>
    `);
        await click("set");
        expect((await sv("mi")).value.tree).eqls(["list", 1, 2, 3]);
        await type("mi", "5, 6");
        expect(await text("p")).eq("5, 6");
        await click("add");
        expect(await text("p")).eq("5, 6, 4");
        expect((await sv("mi")).value.tree).eqls(["list", 5, 6, 4]);
        expect(diagnostics()).eqls([]);
    });

    it("a group holding one list stands for it", async () => {
        const { text, click, diagnostics } = await load(`
    <group name="g"><numberList name="l">1 2</numberList></group>
    <updateValue name="u" target="$g" newValue="$l 3" />
    <p name="p">$l</p>
    `);
        await click("u");
        expect(await text("p")).eq("1, 2, 3");
        expect(diagnostics()).eqls([]);
    });

    it(
        "a property after the whole list is the list's own, not each entry's",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { text, click, diagnostics } = await load(`
    <pointList name="pl">(1,2) (3,4)</pointList>
    <updateValue name="u" target="$pl.x" newValue="7" />
    <p name="p">$pl</p>
    `);
            // names nothing, reported at load (LISTS-2.3); after a list, an
            // error
            expect(diagnostics()).eqls([
                { type: "error", code: "doenet-w0200" },
            ]);
            await click("u");
            expect(await text("p")).eq("(1, 2), (3, 4)");
            expect(diagnostics()).eqls([
                { type: "error", code: "doenet-w0200" },
            ]);
        },
    );

    it("a point list written as a whole keeps every coordinate, from a mathInput list too", async () => {
        const { text, type, diagnostics } = await load(`
    <pointList name="pl" />
    <mathInput list name="mi">$pl</mathInput>
    <p name="p">$pl</p>
    `);
        await type("mi", "(1,2), (3,4,5)");
        expect(await text("p")).eq("(1, 2), (3, 4, 5)");
        expect(diagnostics()).eqls([]);
    });

    it(
        "one entry is still one target",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { text, click, diagnostics } = await load(`
    <numberList name="myList">1 2 3</numberList>
    <pointList name="pl">(1,2) (3,4)</pointList>
    <updateValue name="second" target="$myList[2]" newValue="9" />
    <updateValue name="x" target="$pl[2].x" newValue="7" />
    <p name="p">$myList</p>
    <p name="ppl">$pl</p>
    `);
            await click("second");
            expect(await text("p")).eq("1, 9, 3");
            await click("x");
            expect(await text("ppl")).eq("(1, 2), (7, 4)");
            expect(diagnostics()).eqls([]);
        },
    );
});
