import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { movePoint, updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Brackets around a list (D82, #2711): `<math>($l)</math>` is a tuple of the
 * list's items, `[$l]` an array, `{$l}` a set, and `($l, 7)` and `{$l, 7}`
 * append. A list in brackets is its items written there, so each is compared
 * with the math written out with the items. An empty list gives no items:
 * `($l)` and `[$l]` are a blank (there is no empty tuple), with info
 * `doenet-i0064` at the reference, `{$l}` is `{}`, `($l, 7)` is `7` and
 * `{$l, 7}` is `{7}`.
 */
describe("A list in brackets @group3", async () => {
    /** The maths that put `ref` in brackets, named by what they write. */
    const FORMS = {
        tuple: (ref: string) => `(${ref})`,
        array: (ref: string) => `[${ref}]`,
        set: (ref: string) => `{${ref}}`,
        tupleWith7: (ref: string) => `(${ref}, 7)`,
        setWith7: (ref: string) => `{${ref}, 7}`,
    };
    type Form = keyof typeof FORMS;
    const FORM_NAMES = Object.keys(FORMS) as Form[];

    /** The bracket maths of `ref`, each named `<prefix><form>`. */
    function bracketMaths(ref: string, prefix = "") {
        return FORM_NAMES.map(
            (form) =>
                `<math name="${prefix}${form}">${FORMS[form](ref)}</math>`,
        ).join("\n");
    }

    /** The same maths with the items written out, named `w<form>`. */
    function writtenMaths(items: string[]) {
        return bracketMaths(items.join(", "), "w");
    }

    /** What an empty list gives each form (D82). */
    const EMPTY: Record<Form, any> = {
        tuple: "＿",
        array: "＿",
        set: ["set"],
        tupleWith7: 7,
        setWith7: ["set", 7],
    };

    async function load(doenetML: string, initialState?: any) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        async function trees(prefix = "") {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result: Record<string, any> = {};
            for (const form of FORM_NAMES) {
                result[form] =
                    stateVariables[
                        await resolvePathToNodeIdx(prefix + form)
                    ].stateValues.value.tree;
            }
            return result;
        }
        async function texts() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result: Record<string, string> = {};
            for (const form of FORM_NAMES) {
                result[form] =
                    stateVariables[
                        await resolvePathToNodeIdx(form)
                    ].stateValues.text;
            }
            return result;
        }
        const diagnostics = getDiagnosticsByType(core);
        return {
            core,
            resolvePathToNodeIdx,
            scoreState,
            trees,
            texts,
            diagnostics,
        };
    }

    /** The `doenet-i0064` infos, by the source they mark. */
    function emptyListInfos(diagnostics: { infos: any[] }, doenetML: string) {
        return diagnostics.infos
            .filter((info) => info.code === "doenet-i0064")
            .map((info) =>
                doenetML.slice(
                    info.position.start.offset,
                    info.position.end.offset,
                ),
            );
    }

    /** Each source of a list, with `l` (or `ref`) holding `items`. */
    const SOURCES: {
        name: string;
        ref?: string;
        list: (items: string[]) => string;
    }[] = [
        {
            name: "<list>",
            list: (items) => `<list name="l">${items.join(" ")}</list>`,
        },
        {
            name: "<mathList>",
            list: (items) => `<mathList name="l">${items.join(" ")}</mathList>`,
        },
        {
            name: "<numberList>",
            list: (items) =>
                `<numberList name="l">${items.join(" ")}</numberList>`,
        },
        {
            name: "<sequence>",
            // a sequence of the items `1`, `2`, … only
            list: (items) => `<sequence name="l" length="${items.length}" />`,
        },
        {
            name: "<collect>",
            list: (items) =>
                `<group name="g" hide>${items.map((item) => `<math>${item}</math>`).join("")}</group>
    <collect name="l" from="$g" componentType="math" />`,
        },
    ];

    const ITEM_SETS = {
        "three items": ["3", "1", "3"],
        "one item": ["5"],
    };

    for (const source of SOURCES) {
        for (const [description, givenItems] of Object.entries(ITEM_SETS)) {
            it(`${source.name} of ${description} is its items written in the brackets`, async () => {
                const items =
                    source.name === "<sequence>"
                        ? givenItems.map((_, ind) => String(ind + 1))
                        : givenItems;
                const doenetML = `${source.list(items)}
    ${bracketMaths("$l")}
    ${writtenMaths(items)}
    `;
                const { trees, diagnostics } = await load(doenetML);
                expect(await trees()).eqls(await trees("w"));
                expect(emptyListInfos(diagnostics, doenetML)).eqls([]);
            });
        }

        it(`${source.name} of no items gives the brackets none`, async () => {
            const doenetML = `${source.list([])}
    ${bracketMaths("$l")}
    `;
            const { trees, texts, diagnostics } = await load(doenetML);
            expect(await trees()).eqls(EMPTY);
            expect(await texts()).eqls({
                tuple: "＿",
                array: "＿",
                set: "{}",
                tupleWith7: "7",
                setWith7: "{7}",
            });
            // one info for each of `($l)` and `[$l]`, at the reference
            expect(emptyListInfos(diagnostics, doenetML)).eqls(["$l", "$l"]);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        });
    }

    it("a list of one is the one item, not a tuple of one", async () => {
        const { trees } = await load(`
    <list name="l">5</list>
    ${bracketMaths("$l")}
    `);
        expect(await trees()).eqls({
            tuple: 5,
            array: 5,
            set: ["set", 5],
            tupleWith7: ["tuple", 5, 7],
            setWith7: ["set", 5, 7],
        });
    });

    it("{$l} is what the set written out is, duplicates and all", async () => {
        const { trees } = await load(`
    <list name="l">3 1 3</list>
    ${bracketMaths("$l")}
    ${writtenMaths(["3", "1", "3"])}
    `);
        const set = (await trees()).set;
        expect(set).eqls((await trees("w")).set);
        expect(set).eqls(["set", 3, 1, 3]);
    });

    it("$P.xs is the point's coordinates", async () => {
        const doenetML = `
    <point name="P">(3, 1, 3)</point>
    ${bracketMaths("$P.xs")}
    ${writtenMaths(["3", "1", "3"])}
    `;
        const { trees, diagnostics } = await load(doenetML);
        expect(await trees()).eqls(await trees("w"));
        expect(emptyListInfos(diagnostics, doenetML)).eqls([]);
    });

    it("a list written in the math, in brackets, is its items too, also after a reload", async () => {
        const doenetML = `
    <mathInput name="n" prefill="2" />
    ${bracketMaths(`<sequence length="$n" />`)}
    <math name="emptyList">{<list />}</math>
    <math name="between">(1, <list />, 2)</math>
    <math name="latexSet" format="latex">\\left\\{<sequence length="$n" />\\right\\}</math>
    `;
        const { core, resolvePathToNodeIdx, scoreState, trees } =
            await load(doenetML);
        async function tree(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .value.tree;
        }
        function infos() {
            return emptyListInfos(getDiagnosticsByType(core), doenetML);
        }
        expect(await trees()).eqls({
            tuple: ["tuple", 1, 2],
            array: ["array", 1, 2],
            set: ["set", 1, 2],
            tupleWith7: ["tuple", 1, 2, 7],
            setWith7: ["set", 1, 2, 7],
        });
        expect(await tree("emptyList")).eqls(["set"]);
        expect(await tree("between")).eqls(["tuple", 1, 2]);
        expect(infos()).eqls([]);

        for (const n of ["0", "1", "0"]) {
            await updateMathInputValue({
                latex: n,
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            if (n === "0") {
                expect(await trees()).eqls(EMPTY);
                expect(await tree("latexSet")).eqls(["set"]);
                // one info for each of `(…)` and `[…]`, at the sequence
                expect(infos()).eqls([
                    `<sequence length="$n" />`,
                    `<sequence length="$n" />`,
                ]);
            } else {
                expect(await trees()).eqls({
                    tuple: 1,
                    array: 1,
                    set: ["set", 1],
                    tupleWith7: ["tuple", 1, 7],
                    setWith7: ["set", 1, 7],
                });
                expect(await tree("latexSet")).eqls(["set", 1]);
                expect(infos()).eqls([]);
            }
        }

        // reloaded with no items, then given one
        await core.saveImmediately();
        const reloaded = await load(doenetML, scoreState.state);
        expect(await reloaded.trees()).eqls(EMPTY);
        expect(emptyListInfos(reloaded.diagnostics, doenetML)).eqls([
            `<sequence length="$n" />`,
            `<sequence length="$n" />`,
        ]);
        await updateMathInputValue({
            latex: "1",
            componentIdx: await reloaded.resolvePathToNodeIdx("n"),
            core: reloaded.core,
        });
        expect((await reloaded.trees()).set).eqls(["set", 1]);
        expect(emptyListInfos(reloaded.diagnostics, doenetML)).eqls([]);
    });

    it("a list written in the math beside other values is a mismatch, also in brackets", async () => {
        // Not an item of the brackets: `5`, the empty sequence and `1` are
        // multiplied, so the sequence is a list outside brackets, a type
        // mismatch for every count (D81 item 5, PR F decisions): a blank with
        // `doenet-w0203`, not left out.
        const { core, resolvePathToNodeIdx, diagnostics } = await load(`
    <math name="m">(<math>5</math><sequence length="0" /><math>1</math>, 4)</math>
    `);
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value
                .tree,
        ).eqls(["tuple", ["*", 5, "＿", 1], 4]);
        expect(
            diagnostics.infos.filter((info) => info.code === "doenet-i0064"),
        ).eqls([]);
        expect(diagnostics.warnings.map((warning) => warning.code)).eqls([
            "doenet-w0203",
        ]);
    });

    it("an empty list beside others and inside other operations", async () => {
        const doenetML = `
    <list name="l" />
    <list name="m">a b</list>
    <math name="two">($l, $l)</math>
    <math name="withItems">($l, $m)</math>
    <math name="first">(1, $l)</math>
    <math name="sum">$l + 1</math>
    <math name="bare">$l</math>
    <math name="interval">($l, 7]</math>
    <math name="latex" format="latex">\\left($l\\right)</math>
    <math name="latexSet" format="latex">\\{$l, 7\\}</math>
    `;
        const { core, resolvePathToNodeIdx, diagnostics } =
            await load(doenetML);
        const stateVariables = await core.returnAllStateVariables(false, true);
        async function tree(name: string) {
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .value.tree;
        }
        expect(await tree("two")).eq("＿");
        expect(await tree("withItems")).eqls(["tuple", "a", "b"]);
        expect(await tree("first")).eq(1);
        expect(await tree("sum")).eqls(["+", "＿", 1]);
        expect(await tree("bare")).eq("＿");
        expect(await tree("interval")).eqls([
            "interval",
            ["tuple", "＿", 7],
            ["tuple", false, true],
        ]);
        expect(await tree("latex")).eq("＿");
        expect(await tree("latexSet")).eqls(["set", 7]);
        // brackets holding only empty lists, one info at each; none where
        // the list stands without brackets around it alone
        expect(emptyListInfos(diagnostics, doenetML)).eqls(["$l", "$l", "$l"]);
    });

    /**
     * A point's or vector's coordinates written in brackets take a list's
     * items as coordinates, as `<math>` does (D82): `<point>($l, 7)</point>`
     * is the point `(1, 2, 7)` for `l` of `1 2`, and `<point>(7)</point>`
     * for `l` empty. Brackets holding only empty lists are a blank point,
     * with the info at each list.
     */
    async function pointsAround(
        list: string,
        doenetML = `${list}
    <mathList name="e" />
    <point name="P">($l, 7)</point>
    <vector name="V">($l, 7)</vector>
    <point name="Q">($l)</point>
    <point name="R">($l, $e)</point>
    <point name="S">(1, $l, $e, 2)</point>
    <math name="Pm">$P</math>
    <math name="Px">$P.x</math>
    <math name="Pxs">($P.xs)</math>
    <number name="Pn">$P.numDimensions</number>
    `,
        initialState?: any,
    ) {
        const loaded = await load(doenetML, initialState);
        async function points() {
            const stateVariables = await loaded.core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await loaded.resolvePathToNodeIdx(name)]
                    .stateValues;
            const trees = (values: any[]) => values.map((x: any) => x.tree);
            return {
                P: trees((await sv("P")).xs),
                PnumDimensions: (await sv("P")).numDimensions,
                V: trees((await sv("V")).displacement),
                Q: trees((await sv("Q")).xs),
                R: trees((await sv("R")).xs),
                S: trees((await sv("S")).xs),
                Pm: (await sv("Pm")).value.tree,
                Px: (await sv("Px")).value.tree,
                Pxs: (await sv("Pxs")).value.tree,
                Pn: (await sv("Pn")).value,
            };
        }
        function infos() {
            return emptyListInfos(getDiagnosticsByType(loaded.core), doenetML);
        }
        return { ...loaded, doenetML, points, infos };
    }

    /** What `pointsAround` gives for the items of `l`. */
    function expectedPoints(items: number[]) {
        const P = [...items, 7];
        return {
            P,
            PnumDimensions: P.length,
            V: P,
            Q: items.length === 0 ? ["＿"] : items,
            R: items.length === 0 ? ["＿"] : items,
            S: [1, ...items, 2],
            Pm: P.length === 1 ? 7 : ["vector", ...P],
            Px: P[0],
            // a list in brackets is its items there (D82); a bare list in a
            // math is a mismatch (D81 item 5)
            Pxs: P.length === 1 ? 7 : ["tuple", ...P],
            Pn: P.length,
        };
    }

    for (const [description, items] of Object.entries({
        "no items": [],
        "one item": [1],
        "two items": [1, 2],
    })) {
        for (const tag of ["list", "mathList"]) {
            it(`a <${tag}> of ${description} among a point's or vector's coordinates is its items`, async () => {
                const { points, infos } = await pointsAround(
                    `<${tag} name="l">${items.join(" ")}</${tag}>`,
                );
                expect(await points()).eqls(expectedPoints(items));
                // brackets holding only empty lists: the info at each
                expect(infos()).eqls(
                    items.length === 0 ? ["$l", "$l", "$e"] : [],
                );
            });
        }
    }

    it("an empty list among a point's coordinates is what the point without it is", async () => {
        const { core, resolvePathToNodeIdx } = await load(`
    <list name="l" />
    <point name="P">($l, 7)</point>
    <point name="P7">(7)</point>
    <math name="Pm">$P</math>
    <math name="P7m">$P7</math>
    `);
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("P")).xs.map((x: any) => x.tree)).eqls(
            (await sv("P7")).xs.map((x: any) => x.tree),
        );
        expect((await sv("P")).numDimensions).eq(
            (await sv("P7")).numDimensions,
        );
        expect((await sv("Pm")).value.tree).eqls((await sv("P7m")).value.tree);
    });

    for (const [name, list, ref] of [
        ["referenced", `<sequence name="l" length="$n" />`, "$l"],
        ["written in the point", "", `<sequence length="$n" />`],
    ]) {
        it(`a list ${name} among a point's coordinates as its count changes, and after a reload`, async () => {
            const doenetML = `
    <mathInput name="n" prefill="2" />
    ${list}
    <mathList name="e" />
    <point name="P">(${ref}, 7)</point>
    <vector name="V">(${ref}, 7)</vector>
    <point name="Q">(${ref})</point>
    <point name="R">(${ref}, $e)</point>
    <point name="S">(1, ${ref}, $e, 2)</point>
    <math name="Pm">$P</math>
    <math name="Px">$P.x</math>
    <math name="Pxs">($P.xs)</math>
    <number name="Pn">$P.numDimensions</number>
    `;
            let loaded = await pointsAround("", doenetML);
            async function setCount(n: number) {
                await updateMathInputValue({
                    latex: String(n),
                    componentIdx: await loaded.resolvePathToNodeIdx("n"),
                    core: loaded.core,
                });
            }
            async function check(n: number) {
                const items = Array.from({ length: n }, (_, i) => i + 1);
                expect(await loaded.points()).eqls(expectedPoints(items));
                expect(loaded.infos()).eqls(n === 0 ? [ref, ref, "$e"] : []);
            }

            await check(2);
            for (const n of [0, 1, 0, 2]) {
                await setCount(n);
                await check(n);
            }

            // reloaded with no items, then given one
            await setCount(0);
            await loaded.core.saveImmediately();
            loaded = await pointsAround("", doenetML, loaded.scoreState.state);
            await check(0);
            await setCount(1);
            await check(1);
        });
    }

    it("moving a point whose coordinates come from a list", async () => {
        const { core, resolvePathToNodeIdx } = await load(`
    <mathList name="l">1 2</mathList>
    <mathList name="e" />
    <sequence name="s" length="2" />
    <graph>
      <point name="P">($l, 7)</point>
      <point name="Q">($e, 7)</point>
      <point name="R">($s, 7)</point>
    </graph>
    <math name="lm">($l)</math>
    `);
        async function xs(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[
                await resolvePathToNodeIdx(name)
            ].stateValues.xs.map((x: any) => x.tree);
        }
        async function lm() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("lm")].stateValues
                .value.tree;
        }

        // the list's items are moved, the rest of the point as before
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: 4,
            core,
        });
        expect(await xs("P")).eqls([3, 4, 7]);
        expect(await lm()).eqls(["tuple", 3, 4]);

        // the empty list takes nothing: the point is `(7)`
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("Q"),
            x: 8,
            core,
        });
        expect(await xs("Q")).eqls([8]);

        // a sequence cannot be moved: its items stay, and the other
        // coordinates move as they would anyway
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("R"),
            x: 3,
            y: 4,
            core,
        });
        expect(await xs("R")).eqls([1, 2, 7]);
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("R"),
            x: 3,
            y: 4,
            z: 5,
            core,
        });
        expect(await xs("R")).eqls([1, 2, 5]);
    });

    it("in a repeat, a group and a conditionalContent, as anywhere", async () => {
        // Their content is made as shadows, which inherit no
        // `compositesMustHaveAReplacement`; a math there still reads an
        // empty list as no items.
        const doenetML = `
    <list name="e" />
    <mathList name="l">1 2</mathList>
    <boolean name="b">true</boolean>
    <repeat name="r" for="3 4" valueName="v">
      <math name="A">($e, $v)</math>
      <math name="S">{$e}</math>
      <math name="W">(<sequence length="0" />, $v)</math>
      <point name="P">($e, $v)</point>
      <point name="Q">($l, $v)</point>
    </repeat>
    <group name="g">
      <math name="A">($e, 7)</math>
      <point name="P">($e, 7)</point>
      <point name="B">($e)</point>
    </group>
    <conditionalContent name="c" condition="$b">
      <math name="A">($e, 7)</math>
      <point name="P">($e, 7)</point>
    </conditionalContent>
    <math name="cA">$c.A</math>
    <math name="cP">$c.P</math>
    <select name="s">
      <option>
        <math name="A">($e, 7)</math>
        <math name="N">$e + 1</math>
        <number name="M">$e + 1</number>
      </option>
    </select>
    <repeat name="r2" for="1">
      <math name="N">$e + 1</math>
      <number name="M">$e + 1</number>
    </repeat>
    <p name="top">
      <math name="N">$e + 1</math>
      <number name="M">$e + 1</number>
    </p>
    <group name="g2">
      <math name="X">($e) + x</math>
      <mathInput name="mi" bindValueTo="$X" />
    </group>
    `;
        const { core, resolvePathToNodeIdx, diagnostics } =
            await load(doenetML);
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        expect((await sv("r[1].A")).value.tree).eq(3);
        expect((await sv("r[2].A")).value.tree).eq(4);
        expect((await sv("r[1].S")).value.tree).eqls(["set"]);
        expect((await sv("r[1].W")).value.tree).eq(3);
        expect((await sv("r[2].P")).xs.map((x: any) => x.tree)).eqls([4]);
        expect((await sv("r[1].Q")).xs.map((x: any) => x.tree)).eqls([1, 2, 3]);
        expect((await sv("g.A")).value.tree).eq(7);
        expect((await sv("g.P")).xs.map((x: any) => x.tree)).eqls([7]);
        expect((await sv("g.B")).xs.map((x: any) => x.tree)).eqls(["＿"]);
        expect((await sv("cA")).value.tree).eq(7);
        expect((await sv("cP")).value.tree).eq(7);
        expect((await sv("s.A")).value.tree).eq(7);
        // outside brackets, a list is a mismatch, a blank (D81 item 5)
        for (const prefix of ["top.", "r2[1].", "s."]) {
            expect((await sv(`${prefix}N`)).value.tree, prefix).eqls([
                "+",
                "＿",
                1,
            ]);
            expect((await sv(`${prefix}M`)).value, prefix).eqls(NaN);
        }
        expect(emptyListInfos(diagnostics, doenetML)).eqls(["$e", "$e"]);

        // typing over `＿ + x` is refused there too, as at top level
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("g2.mi"),
            core,
        });
        const after = await core.returnAllStateVariables(false, true);
        expect(
            after[await resolvePathToNodeIdx("g2.X")].stateValues.value.tree,
        ).eqls(["+", "＿", "x"]);
    });

    it("a copy of a math with a list written in it is what the math is", async () => {
        // In a copy (`$p`, `<math extend>` in a repeat), the written list is
        // the replacement of the `_copy` that copies the `<p>`, not a
        // reference: it is read as where it is written, beside other
        // children or in brackets, and its info is at the list. Outside
        // brackets it is a mismatch, decided at load where it is written.
        const doenetML = `
    <mathList name="e" />
    <p name="p">
      <math name="A"><sequence length="0" /> + 1</math>
      <math name="B">x <sequence length="0" /> y</math>
      <math name="C"><sequence length="0" /> <sequence length="2" /></math>
      <math name="D">(<sequence length="0" />, 7)</math>
      <math name="E">$e + 1</math>
      <math name="F">[<sequence length="0" />]</math>
    </p>
    <p name="p2" extend="$p" />
    <repeat name="r" for="1"><math name="A" extend="$p.A" /></repeat>
    `;
        const { core, resolvePathToNodeIdx, diagnostics } =
            await load(doenetML);
        const stateVariables = await core.returnAllStateVariables(false, true);
        const text = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.text;
        // a list outside brackets is a mismatch, a blank, for every count
        // (D81 item 5, PR F decisions)
        const expected = {
            A: "＿ + 1",
            B: "x ＿ y",
            C: "＿ ＿",
            D: "7",
            E: "＿ + 1",
            F: "＿",
        };
        for (const [name, value] of Object.entries(expected)) {
            expect(await text(`p.${name}`), name).eq(value);
            expect(await text(`p2.${name}`), `p2.${name}`).eq(value);
        }
        expect(await text("r[1].A")).eq("＿ + 1");
        expect(emptyListInfos(diagnostics, doenetML)).eqls([
            `<sequence length="0" />`,
        ]);
    });

    it("a list's entry whose value is a list is one coordinate", async () => {
        // `$k` is one entry of `l` (D81), so `($l)` has two coordinates, as
        // `($k, 3)` written out does; the math's own value merges them. (A
        // math whose value is a list is computed: a written one is
        // `doenet-e0098`, D81.)
        const { core, resolvePathToNodeIdx } = await load(`
    <convertSetToList name="k">{1, 2}</convertSetToList>
    <list name="l">$k <math>3</math></list>
    <graph>
      <point name="P">($l)</point>
      <point name="Q">($l, 7)</point>
    </graph>
    <point name="W">($k, 3)</point>
    `);
        async function xs(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[
                await resolvePathToNodeIdx(name)
            ].stateValues.xs.map((x: any) => x.tree);
        }
        expect(await xs("P")).eqls(await xs("W"));
        expect(await xs("P")).eqls([["list", 1, 2], 3]);
        expect(await xs("Q")).eqls([["list", 1, 2], 3, 7]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 8,
            y: 9,
            core,
        });
        // the operator takes no write, so the first coordinate stays
        expect(await xs("P")).eqls([["list", 1, 2], 9]);
        expect(await xs("Q")).eqls([["list", 1, 2], 9, 7]);
    });

    it("an input bound to the math types over the value it shows (INT-1)", async () => {
        // The math shows its value with the empty list taken out; typing
        // over it writes back as typing over `(＿, x)` did before.
        const { core, resolvePathToNodeIdx } = await load(`
    <mathList name="l" />
    <mathList name="m">a b</mathList>
    <math name="b">($l, x)</math>
    <mathInput name="bi" bindValueTo="$b" />
    <math name="c">($l, $m)</math>
    <mathInput name="ci" bindValueTo="$c" />
    <math name="mm">($m)</math>
    <math name="e">{$l}</math>
    <mathInput name="ei" bindValueTo="$e" />
    <math name="w">(<sequence length="0" />, $l, x)</math>
    <mathInput name="wi" bindValueTo="$w" />
    `);
        async function tree(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .value.tree;
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        expect(await tree("b")).eqls("x");
        expect(await tree("c")).eqls(["tuple", "a", "b"]);

        await type("bi", "y");
        expect(await tree("b")).eqls("y");
        expect(await tree("bi")).eqls("y");

        await type("ci", "(c, d)");
        expect(await tree("c")).eqls(["tuple", "c", "d"]);
        expect(await tree("mm")).eqls(["tuple", "c", "d"]);

        // three items for the two shown: refused, the input snaps back
        await type("ci", "(e, f, g)");
        expect(await tree("c")).eqls(["tuple", "c", "d"]);
        expect(await tree("ci")).eqls(["tuple", "c", "d"]);

        // brackets holding only an empty list take nothing typed
        await type("ei", "\\{5\\}");
        expect(await tree("e")).eqls(["set"]);
        expect(await tree("ei")).eqls(["set"]);

        // an empty list written in the math beside a referenced one
        expect(await tree("w")).eqls("x");
        await type("wi", "y");
        expect(await tree("w")).eqls("y");
        expect(await tree("wi")).eqls("y");
    });

    it("text typed into the math stays as a list in it changes its count, and after a reload (INT-1)", async () => {
        // Typing over the text of the math writes the text; the list's items
        // are read again when its count changes, the text typed is kept.
        const doenetML = `
    <mathInput name="n" prefill="2" />
    <sequence name="l" length="$n" hide />
    <math name="written">(<sequence length="$n" />, x)</math>
    <mathInput name="writtenInput" bindValueTo="$written" />
    <math name="referenced">($l, x)</math>
    <mathInput name="referencedInput" bindValueTo="$referenced" />
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await load(doenetML);
        async function tree(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .value.tree;
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function check(items: number[], last: string) {
            const value = items.length === 0 ? last : ["tuple", ...items, last];
            expect(await tree("written")).eqls(value);
            expect(await tree("writtenInput")).eqls(value);
            expect(await tree("referenced")).eqls(value);
            expect(await tree("referencedInput")).eqls(value);
        }

        await check([1, 2], "x");
        await type("writtenInput", "(1, 2, y)");
        await type("referencedInput", "(1, 2, y)");
        await check([1, 2], "y");

        await type("n", "3");
        await check([1, 2, 3], "y");
        await type("n", "0");
        await check([], "y");
        await type("writtenInput", "z");
        await type("referencedInput", "z");
        await check([], "z");
        await type("n", "1");
        await check([1], "z");

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await load(
            doenetML,
            scoreState.state,
        ));
        await check([1], "z");
        await type("n", "2");
        await check([1, 2], "z");
    });

    it("other maths built from children take the value without the empty list", async () => {
        const { core, resolvePathToNodeIdx } = await load(`
    <list name="l" />
    <number name="num">($l, 7)</number>
    <function name="f">{$l, x}</function>
    <math name="f2">$$f(2)</math>
    <math name="nested">(<math>($l, 7)</math>, 1)</math>
    `);
        const stateVariables = await core.returnAllStateVariables(false, true);
        async function stateValues(name: string) {
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        expect((await stateValues("num")).value).eq(7);
        expect((await stateValues("f")).formula.tree).eqls(["set", "x"]);
        expect((await stateValues("f2")).value.tree).eqls(["set", 2]);
        expect((await stateValues("nested")).value.tree).eqls(["tuple", 7, 1]);
    });

    /** The bracket maths of a list counted by a `<mathInput>`. */
    const LIVE_SOURCES = [
        {
            name: "a <sequence>",
            list: `<sequence name="l" length="$n" />`,
            items: (n: number) => Array.from({ length: n }, (_, i) => i + 1),
        },
        {
            name: "a <collect> from a <repeat>",
            list: `<group name="g" hide><repeat for="$s" valueName="v"><math simplify>2$v</math></repeat></group>
    <sequence name="s" length="$n" hide />
    <collect name="l" from="$g" componentType="math" />`,
            items: (n: number) =>
                Array.from({ length: n }, (_, i) => 2 * (i + 1)),
        },
    ];

    function expected(items: number[]) {
        if (items.length === 0) {
            return EMPTY;
        }
        if (items.length === 1) {
            return {
                tuple: items[0],
                array: items[0],
                set: ["set", items[0]],
                tupleWith7: ["tuple", items[0], 7],
                setWith7: ["set", items[0], 7],
            };
        }
        return {
            tuple: ["tuple", ...items],
            array: ["array", ...items],
            set: ["set", ...items],
            tupleWith7: ["tuple", ...items, 7],
            setWith7: ["set", ...items, 7],
        };
    }

    for (const source of LIVE_SOURCES) {
        it(`${source.name} as its count changes, and after a reload`, async () => {
            const doenetML = `
    <mathInput name="n" prefill="3" />
    ${source.list}
    ${bracketMaths("$l")}
    `;
            let { core, resolvePathToNodeIdx, scoreState, trees, diagnostics } =
                await load(doenetML);

            async function setCount(n: number) {
                await updateMathInputValue({
                    latex: String(n),
                    componentIdx: await resolvePathToNodeIdx("n"),
                    core,
                });
            }
            async function check(n: number) {
                expect(await trees()).eqls(expected(source.items(n)));
                expect(emptyListInfos(diagnostics, doenetML)).eqls(
                    n === 0 ? ["$l", "$l"] : [],
                );
            }

            await check(3);
            for (const n of [0, 1, 0, 2, 1, 0]) {
                await setCount(n);
                await check(n);
            }

            // reloaded with no items, then given one
            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState, trees, diagnostics } =
                await load(doenetML, scoreState.state));
            await check(0);
            await setCount(1);
            await check(1);

            // reloaded with one item, then given none
            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState, trees, diagnostics } =
                await load(doenetML, scoreState.state));
            await check(1);
            await setCount(0);
            await check(0);
        });
    }
});
