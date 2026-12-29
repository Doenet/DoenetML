import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    movePoint,
    moveVector,
    submitAnswer,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Brackets around a list (LISTS-2.9, #2711): `<math>($l)</math>` is a tuple of the
 * list's items, `[$l]` an array, `{$l}` a set, `⟨$l⟩` a vector, and
 * `($l, 7)`, `{$l, 7}` and `⟨$l, 7⟩` append. A list in brackets is its items written there, so each is compared
 * with the math written out with the items. An empty list gives no items:
 * `($l)`, `[$l]` and `⟨$l⟩` are a blank (there is no empty tuple), with info
 * `doenet-i0064` at the reference, `{$l}` is `{}`, `($l, 7)` and `⟨$l, 7⟩`
 * are `7` and `{$l, 7}` is `{7}`.
 */
describe("A list in brackets @group3", async () => {
    /** The maths that put `ref` in brackets, named by what they write. */
    const FORMS = {
        tuple: (ref: string) => `(${ref})`,
        array: (ref: string) => `[${ref}]`,
        set: (ref: string) => `{${ref}}`,
        tupleWith7: (ref: string) => `(${ref}, 7)`,
        setWith7: (ref: string) => `{${ref}, 7}`,
        vector: (ref: string) => `⟨${ref}⟩`,
        vectorWith7: (ref: string) => `⟨${ref}, 7⟩`,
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

    /** What an empty list gives each form (LISTS-2.9). */
    const EMPTY: Record<Form, any> = {
        tuple: "＿",
        array: "＿",
        set: ["set"],
        tupleWith7: 7,
        setWith7: ["set", 7],
        vector: "＿",
        vectorWith7: 7,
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
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
            core,
            doenetML,
        );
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
            it(
                `${source.name} of ${description} is its items written in the brackets`,
                { tags: principle("LISTS-2.9") },
                async () => {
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
                },
            );
        }

        it(
            `${source.name} of no items gives the brackets none`,
            { tags: principle("LISTS-2.9") },
            async () => {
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
                    vector: "＿",
                    vectorWith7: "7",
                });
                // one info for each of `($l)`, `[$l]` and `⟨$l⟩`, at the reference
                expect(emptyListInfos(diagnostics, doenetML)).eqls([
                    "$l",
                    "$l",
                    "$l",
                ]);
                expect(diagnostics.errors).eqls([]);
                expect(diagnostics.warnings).eqls([]);
            },
        );
    }

    // An empty `<sort>`, `<shuffle>` or `<repeat>` stays a composite, not a
    // list (a repeat whose template math has a name stays one at any
    // count), and gives the brackets no items just as a list does
    const EMPTY_COMPOSITES: [string, string][] = [
        ["<sort>", `<sort name="l"></sort>`],
        ["<shuffle>", `<shuffle name="l"></shuffle>`],
        [
            "<repeat>",
            `<mathList name="z" /><repeat name="l" for="$z" valueName="v"><math name="m">$v</math></repeat>`,
        ],
    ];
    for (const [name, source] of EMPTY_COMPOSITES) {
        it(
            `an empty ${name} gives the brackets none`,
            { tags: principle("LISTS-2.9") },
            async () => {
                const doenetML = `${source}
    ${bracketMaths("$l")}
    `;
                const { trees, texts, diagnostics } = await load(doenetML);
                expect(await trees()).eqls(EMPTY);
                expect((await texts()).setWith7).eq("{7}");
                // one info for each of `($l)`, `[$l]` and `⟨$l⟩`
                expect(emptyListInfos(diagnostics, doenetML)).eqls([
                    "$l",
                    "$l",
                    "$l",
                ]);
                expect(diagnostics.errors).eqls([]);
                expect(diagnostics.warnings).eqls([]);
            },
        );
    }

    it(
        "a repeat over an input's list gives the brackets its items, none when the input is empty",
        { tags: principle("LISTS-2.9") },
        async () => {
            const doenetML = `
    <mathInput list name="mi" />
    <repeat name="l" for="$mi" valueName="v"><math name="m">$v</math></repeat>
    ${bracketMaths("$l")}
    `;
            const { core, resolvePathToNodeIdx, trees } = await load(doenetML);
            expect(await trees()).eqls(EMPTY);
            expect(emptyListInfos(getDiagnosticsByType(core), doenetML)).eqls([
                "$l",
                "$l",
                "$l",
            ]);
            await updateMathInputValue({
                latex: "1, 2",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await trees()).eqls({
                tuple: ["tuple", 1, 2],
                array: ["array", 1, 2],
                set: ["set", 1, 2],
                tupleWith7: ["tuple", 1, 2, 7],
                setWith7: ["set", 1, 2, 7],
                vector: ["altvector", 1, 2],
                vectorWith7: ["altvector", 1, 2, 7],
            });
        },
    );

    it(
        "a list of one is the one item, not a tuple of one",
        { tags: principle("LISTS-2.9") },
        async () => {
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
                vector: 5,
                vectorWith7: ["altvector", 5, 7],
            });
        },
    );

    it(
        "{$l} is what the set written out is, duplicates and all",
        { tags: principle("LISTS-2.9") },
        async () => {
            const { trees } = await load(`
    <list name="l">3 1 3</list>
    ${bracketMaths("$l")}
    ${writtenMaths(["3", "1", "3"])}
    `);
            const set = (await trees()).set;
            expect(set).eqls((await trees("w")).set);
            expect(set).eqls(["set", 3, 1, 3]);
        },
    );

    it(
        "$P.xs is the point's coordinates",
        { tags: principle("LISTS-2.9") },
        async () => {
            const doenetML = `
    <point name="P">(3, 1, 3)</point>
    ${bracketMaths("$P.xs")}
    ${writtenMaths(["3", "1", "3"])}
    `;
            const { trees, diagnostics } = await load(doenetML);
            expect(await trees()).eqls(await trees("w"));
            expect(emptyListInfos(diagnostics, doenetML)).eqls([]);
        },
    );

    it(
        "a list written in the math, in brackets, is its items too, also after a reload",
        { tags: principle("LISTS-2.9") },
        async () => {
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
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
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
                vector: ["altvector", 1, 2],
                vectorWith7: ["altvector", 1, 2, 7],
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
                    // one info for each of `(…)`, `[…]` and `⟨…⟩`, at the sequence
                    expect(infos()).eqls(
                        Array(3).fill(`<sequence length="$n" />`),
                    );
                } else {
                    expect(await trees()).eqls({
                        tuple: 1,
                        array: 1,
                        set: ["set", 1],
                        tupleWith7: ["tuple", 1, 7],
                        setWith7: ["set", 1, 7],
                        vector: 1,
                        vectorWith7: ["altvector", 1, 7],
                    });
                    expect(await tree("latexSet")).eqls(["set", 1]);
                    expect(infos()).eqls([]);
                }
            }

            // reloaded with no items, then given one
            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            expect(await reloaded.trees()).eqls(EMPTY);
            expect(emptyListInfos(reloaded.diagnostics, doenetML)).eqls(
                Array(3).fill(`<sequence length="$n" />`),
            );
            await updateMathInputValue({
                latex: "1",
                componentIdx: await reloaded.resolvePathToNodeIdx("n"),
                core: reloaded.core,
            });
            expect((await reloaded.trees()).set).eqls(["set", 1]);
            expect(emptyListInfos(reloaded.diagnostics, doenetML)).eqls([]);
        },
    );

    it(
        "a list written in the math beside other values is a mismatch, also in brackets",
        { tags: principle("LISTS-2.9") },
        async () => {
            // Not an item of the brackets: `5`, the empty sequence and `1` are
            // multiplied, so the sequence is a list outside brackets, a type
            // mismatch for every count (LISTS-1.7, PR F decisions): a blank with
            // `doenet-w0203`, not left out.
            const { core, resolvePathToNodeIdx, diagnostics } = await load(`
    <math name="m">(<math>5</math><sequence length="0" /><math>1</math>, 4)</math>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("m")].stateValues
                    .value.tree,
            ).eqls(["tuple", ["*", 5, "＿", 1], 4]);
            expect(
                diagnostics.infos.filter(
                    (info) => info.code === "doenet-i0064",
                ),
            ).eqls([]);
            expect(diagnostics.warnings.map((warning) => warning.code)).eqls([
                "doenet-w0203",
            ]);
        },
    );

    it(
        "an empty list beside others and inside other operations",
        { tags: principle("LISTS-2.9") },
        async () => {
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
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function tree(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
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
            expect(emptyListInfos(diagnostics, doenetML)).eqls([
                "$l",
                "$l",
                "$l",
            ]);
        },
    );

    /**
     * A point's or vector's coordinates written in brackets take a list's
     * items as coordinates, as `<math>` does (LISTS-2.9): `<point>($l, 7)</point>`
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
            // a list in brackets is its items there (LISTS-2.9); a bare list in a
            // math is a mismatch (LISTS-1.7)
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
            it(
                `a <${tag}> of ${description} among a point's or vector's coordinates is its items`,
                { tags: principle("LISTS-2.9") },
                async () => {
                    const { points, infos } = await pointsAround(
                        `<${tag} name="l">${items.join(" ")}</${tag}>`,
                    );
                    expect(await points()).eqls(expectedPoints(items));
                    // brackets holding only empty lists: the info at each
                    expect(infos()).eqls(
                        items.length === 0 ? ["$l", "$l", "$e"] : [],
                    );
                },
            );
        }
    }

    it(
        "an empty list among a point's coordinates is what the point without it is",
        { tags: principle("LISTS-2.9") },
        async () => {
            const { core, resolvePathToNodeIdx } = await load(`
    <list name="l" />
    <point name="P">($l, 7)</point>
    <point name="P7">(7)</point>
    <math name="Pm">$P</math>
    <math name="P7m">$P7</math>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await sv("P")).xs.map((x: any) => x.tree)).eqls(
                (await sv("P7")).xs.map((x: any) => x.tree),
            );
            expect((await sv("P")).numDimensions).eq(
                (await sv("P7")).numDimensions,
            );
            expect((await sv("Pm")).value.tree).eqls(
                (await sv("P7m")).value.tree,
            );
        },
    );

    it(
        "a vector of one coordinate, an empty list beside it, moves by its head",
        { tags: principle("LISTS-2.9") },
        async () => {
            // `($e, 7)` of an empty `e` is the 1-D vector `(7)`, which moves
            // along its one axis (#2772)
            const { core, resolvePathToNodeIdx } = await load(`
    <list name="e" />
    <graph>
        <vector name="v">($e, 7)</vector>
        <vector name="v7">(7)</vector>
    </graph>
    `);
            for (const name of ["v", "v7"]) {
                await moveVector({
                    componentIdx: await resolvePathToNodeIdx(name),
                    headcoords: [9],
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect(
                    sv.displacement.map((x: any) => x.tree),
                    name,
                ).eqls([9]);
                expect(
                    sv.head.map((x: any) => x.tree),
                    name,
                ).eqls([9]);
            }
        },
    );

    for (const [name, list, ref] of [
        ["referenced", `<sequence name="l" length="$n" />`, "$l"],
        ["written in the point", "", `<sequence length="$n" />`],
    ]) {
        it(
            `a list ${name} among a point's coordinates as its count changes, and after a reload`,
            { tags: principle("LISTS-2.9") },
            async () => {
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
                    expect(loaded.infos()).eqls(
                        n === 0 ? [ref, ref, "$e"] : [],
                    );
                }

                await check(2);
                for (const n of [0, 1, 0, 2]) {
                    await setCount(n);
                    await check(n);
                }

                // reloaded with no items, then given one
                await setCount(0);
                await loaded.core.saveImmediately();
                loaded = await pointsAround(
                    "",
                    doenetML,
                    loaded.scoreState.state,
                );
                await check(0);
                await setCount(1);
                await check(1);
            },
        );
    }

    it(
        "moving a point whose coordinates come from a list",
        { tags: principle("LISTS-2.9") },
        async () => {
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
                return stateVariables[await resolvePathToNodeIdx("lm")]
                    .stateValues.value.tree;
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
        },
    );

    it(
        "in a repeat, a group and a conditionalContent, as anywhere",
        { tags: principle("LISTS-2.9") },
        async () => {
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
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            expect((await sv("r[1].A")).value.tree).eq(3);
            expect((await sv("r[2].A")).value.tree).eq(4);
            expect((await sv("r[1].S")).value.tree).eqls(["set"]);
            expect((await sv("r[1].W")).value.tree).eq(3);
            expect((await sv("r[2].P")).xs.map((x: any) => x.tree)).eqls([4]);
            expect((await sv("r[1].Q")).xs.map((x: any) => x.tree)).eqls([
                1, 2, 3,
            ]);
            expect((await sv("g.A")).value.tree).eq(7);
            expect((await sv("g.P")).xs.map((x: any) => x.tree)).eqls([7]);
            expect((await sv("g.B")).xs.map((x: any) => x.tree)).eqls(["＿"]);
            expect((await sv("cA")).value.tree).eq(7);
            expect((await sv("cP")).value.tree).eq(7);
            expect((await sv("s.A")).value.tree).eq(7);
            // outside brackets, a list is a mismatch, a blank (LISTS-1.7)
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
                after[await resolvePathToNodeIdx("g2.X")].stateValues.value
                    .tree,
            ).eqls(["+", "＿", "x"]);
        },
    );

    it(
        "a copy of a math with a list written in it is what the math is",
        { tags: principle("LISTS-2.9") },
        async () => {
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
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const text = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text;
            // a list outside brackets is a mismatch, a blank, for every count
            // (LISTS-1.7, PR F decisions)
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
        },
    );

    it(
        "a list's entry whose value is a list is one coordinate",
        { tags: principle("LISTS-2.9") },
        async () => {
            // `$k` is one entry of `l` (LISTS-1.7), so `($l)` has two coordinates, as
            // `($k, 3)` written out does; the math's own value merges them. (A
            // math whose value is a list is computed: a written one is
            // `doenet-e0098`, LISTS-1.7.)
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
        },
    );

    it(
        "a written {} is the empty set, as {$l} of an empty list is",
        { tags: [...principle("LISTS-2.9"), "internal"] },
        async () => {
            // LISTS-2.9: `{$l}` does what the set written out does, so `{}` written,
            // or typed, is the empty set, not a set holding a blank
            const { core, resolvePathToNodeIdx } = await load(`
    <mathList name="l" />
    <math name="s">{$l}</math>
    <math name="written">{}</math>
    <math name="spaced">{ }</math>
    <math name="latex" format="latex">\\{\\}</math>
    <math name="leftRight" format="latex">\\left\\{ \\right\\}</math>
    <math name="nested">{x, {}}</math>
    <math name="decimal" displayDigits="20">{35203423.02352343201, {}}</math>
    <math name="decimalLatex" format="latex" displayDigits="20">\\{35203423.02352343201, \\{\\}\\}</math>
    <math name="endpoint">[{}, 2)</math>
    <math name="chain">{} < x <= 2</math>
    <boolean name="equal">$s = {}</boolean>
    <answer name="ans">$s</answer>
    `);
            async function stateValues(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }
            for (const name of [
                "s",
                "written",
                "spaced",
                "latex",
                "leftRight",
            ]) {
                expect((await stateValues(name)).value.tree, name).eqls([
                    "set",
                ]);
            }
            expect((await stateValues("nested")).value.tree).eqls([
                "set",
                "x",
                ["set"],
            ]);
            expect((await stateValues("equal")).value).eq(true);
            // also an endpoint of an interval and a term of a chain of
            // relations, which have no component paths
            expect((await stateValues("endpoint")).text).eq("[{}, 2)");
            expect((await stateValues("chain")).text).eq("{} < x ≤ 2");
            // the rest of the math keeps its decimals as written
            for (const name of ["decimal", "decimalLatex"]) {
                expect((await stateValues(name)).text, name).eq(
                    "{35203423.02352343201, {}}",
                );
            }

            const ansIdx = await resolvePathToNodeIdx("ans");
            const inputIdx = (await stateValues("ans")).inputChildren[0]
                .componentIdx;
            await updateMathInputValue({
                latex: "\\{\\}",
                componentIdx: inputIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            expect((await stateValues("ans")).creditAchieved).eq(1);
        },
    );

    it(
        "brackets written with \\left and \\right hold a list's items as the brackets alone do",
        { tags: principle("LISTS-2.9") },
        async () => {
            const doenetML = `
    <mathList name="l">1 2</mathList>
    <math name="set" format="latex">\\left\\{$l\\right\\}</math>
    <math name="setWith7" format="latex">\\left\\{$l, 7\\right\\}</math>
    <math name="array" format="latex">\\left[$l\\right]</math>
    <math name="tupleAfter7" format="latex">\\left(7, $l\\right)</math>
    <math name="vector" format="latex">\\left\\langle $l \\right\\rangle</math>
    <math name="writtenSet" format="latex">\\left\\{<sequence length="2" />\\right\\}</math>
    `;
            const { core, resolvePathToNodeIdx } = await load(doenetML);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function tree(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
            }
            expect(await tree("set")).eqls(["set", 1, 2]);
            expect(await tree("setWith7")).eqls(["set", 1, 2, 7]);
            expect(await tree("array")).eqls(["array", 1, 2]);
            expect(await tree("tupleAfter7")).eqls(["tuple", 7, 1, 2]);
            expect(await tree("vector")).eqls(["altvector", 1, 2]);
            expect(await tree("writtenSet")).eqls(["set", 1, 2]);
        },
    );

    it(
        "an interval written with more than two endpoints is a blank with a warning",
        { tags: principle("VALUES-1.2", "DIAGNOSTICS-2.4", "LISTS-2.9") },
        async () => {
            // VALUES-1.2: a blank the DoenetML decides has a diagnostic; it is
            // written, so a warning. A list in the brackets is its items.
            const doenetML = `
    <mathInput name="n" prefill="2" />
    <sequence name="l" length="$n" hide />
    <math name="three">[1, 2, 7)</math>
    <math name="four">(1, 2, 3, 4]</math>
    <math name="latex" format="latex">\\left[1, 2, 7\\right)</math>
    <math name="ofList">[$l, 7)</math>
    <math name="two">[1, 7)</math>
    <math name="array">[1, 2, 7]</math>
    <math name="copied" copy="$three" />
    <math name="extended" extend="$three" />
    <interval name="interval">[1, 2, 7)</interval>
    `;
            const { core, resolvePathToNodeIdx } = await load(doenetML);
            async function tree(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
            }
            function warnings() {
                return getDiagnosticsByType(core).warnings.map((warning) => [
                    warning.code,
                    doenetML.slice(
                        warning.position.start.offset,
                        warning.position.end.offset,
                    ),
                    warning.message,
                ]);
            }
            const message = (count: number) =>
                `This math is written as an interval with ${count} endpoints, so it is a blank: an interval has two, as \`[1, 7)\` does. For a tuple or an array of the values, put them in brackets of one kind, as in \`(1, 2, 7)\` or \`[1, 2, 7]\`.`;
            // once, at the math written, not at a copy of it (DIAGNOSTICS-2.4)
            const warningOf = (name: string, count: number) => {
                const source = doenetML.match(
                    new RegExp(
                        `<(math|interval) name="${name}"[^>]*>.*?</\\1>`,
                    ),
                )![0];
                return ["doenet-w0225", source, message(count)];
            };

            for (const name of [
                "three",
                "four",
                "latex",
                "ofList",
                "copied",
                "extended",
                "interval",
            ]) {
                expect(await tree(name), name).eq("＿");
            }
            expect(await tree("two")).eqls([
                "interval",
                ["tuple", 1, 7],
                ["tuple", true, false],
            ]);
            expect(await tree("array")).eqls(["array", 1, 2, 7]);
            expect(warnings()).eqls([
                warningOf("three", 3),
                warningOf("four", 4),
                warningOf("latex", 3),
                warningOf("ofList", 3),
                warningOf("interval", 3),
            ]);

            // with one item, `[$l, 7)` is an interval, and the warning goes
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            expect(await tree("ofList")).eqls([
                "interval",
                ["tuple", 1, 7],
                ["tuple", true, false],
            ]);
            expect(warnings()).eqls([
                warningOf("three", 3),
                warningOf("four", 4),
                warningOf("latex", 3),
                warningOf("interval", 3),
            ]);
        },
    );

    it(
        "brackets around only an empty list that only group it give no info",
        { tags: principle("LISTS-2.9") },
        async () => {
            // The parser reads brackets around one value as grouping it:
            // `(($l), 7)` is `($l, 7)`, which is `7`, with nothing blank.
            // Brackets that are a blank have the info, nested or not.
            const doenetML = `
    <list name="l" />
    <math name="groupedRound">(($l), 7)</math>
    <math name="groupedSquare">([$l], 7)</math>
    <math name="groupedAngle">⟨⟨$l⟩, 7⟩</math>
    <math name="groupedInSet">{($l)}</math>
    <math name="twice">(($l))</math>
    <math name="inSum">(($l) + 1, 7)</math>
    <math name="inLatexGroup" format="latex">\\frac{($l)}{2}</math>
    `;
            const { core, resolvePathToNodeIdx, diagnostics } =
                await load(doenetML);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function tree(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
            }
            expect(await tree("groupedRound")).eq(7);
            expect(await tree("groupedSquare")).eq(7);
            expect(await tree("groupedAngle")).eq(7);
            expect(await tree("groupedInSet")).eqls(["set"]);
            expect(await tree("twice")).eq("＿");
            expect(await tree("inSum")).eqls(["tuple", ["+", "＿", 1], 7]);
            expect(await tree("inLatexGroup")).eqls(["/", "＿", 2]);

            // an info for each blank, in `twice`, `inSum` and `inLatexGroup`
            const infos = diagnostics.infos.filter(
                (info) => info.code === "doenet-i0064",
            );
            const mathOf = (offset: number) =>
                doenetML.slice(0, offset).match(/<math name="(\w+)"[^<]*$/)![1];
            expect(
                infos.map((info) => mathOf(info.position.start.offset)),
            ).eqls(["twice", "inSum", "inLatexGroup"]);
            expect(infos[0].message).toContain(
                "there is no empty tuple, array or vector",
            );
        },
    );

    it(
        "angle brackets around a list, in either spelling, and a point's or vector's coordinates",
        { tags: principle("LISTS-2.9") },
        async () => {
            // LISTS-2.9, amended: `⟨$l⟩` follows the round brackets' rules
            for (const [items, expected] of [
                [
                    "3 1 3",
                    {
                        vector: ["altvector", 3, 1, 3],
                        vectorWith7: ["altvector", 3, 1, 3, 7],
                        coords: [3, 1, 3, 7],
                    },
                ],
                [
                    "5",
                    {
                        vector: 5,
                        vectorWith7: ["altvector", 5, 7],
                        coords: [5, 7],
                    },
                ],
                ["", { vector: "＿", vectorWith7: 7, coords: [7] }],
            ] as const) {
                const doenetML = `
    <mathList name="l">${items}</mathList>
    <math name="unicode">⟨$l⟩</math>
    <math name="unicodeWith7">⟨$l, 7⟩</math>
    <math name="latex" format="latex">\\langle $l \\rangle</math>
    <math name="latexWith7" format="latex">\\langle $l, 7 \\rangle</math>
    <math name="leftRight" format="latex">\\left\\langle $l \\right\\rangle</math>
    <math name="leftRightWith7" format="latex">\\left\\langle $l, 7 \\right\\rangle</math>
    <graph>
        <point name="P">⟨$l, 7⟩</point>
        <vector name="V">⟨$l, 7⟩</vector>
    </graph>
    `;
                const { core, resolvePathToNodeIdx, diagnostics } =
                    await load(doenetML);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                async function stateValues(name: string) {
                    return stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                }
                for (const name of ["unicode", "latex", "leftRight"]) {
                    expect((await stateValues(name)).value.tree, name).eqls(
                        expected.vector,
                    );
                    expect(
                        (await stateValues(name + "With7")).value.tree,
                        name,
                    ).eqls(expected.vectorWith7);
                }
                expect(
                    (await stateValues("P")).xs.map((x: any) => x.tree),
                ).eqls(expected.coords);
                expect(
                    (await stateValues("V")).displacement.map(
                        (x: any) => x.tree,
                    ),
                ).eqls(expected.coords);
                // one info for each of `⟨$l⟩`, `\langle $l \rangle` and
                // `\left\langle $l \right\rangle` of no items
                expect(emptyListInfos(diagnostics, doenetML)).eqls(
                    items === "" ? ["$l", "$l", "$l"] : [],
                );
                expect(diagnostics.warnings).eqls([]);
            }
        },
    );

    it(
        "an input bound to a math with a list in angle brackets types over the value it shows (INTERACTION-1.1)",
        { tags: principle("INTERACTION-1.1", "LISTS-2.9") },
        async () => {
            const { core, resolvePathToNodeIdx } = await load(`
    <mathList name="l" />
    <mathList name="m">a b</mathList>
    <math name="b">⟨$l, x⟩</math>
    <mathInput name="bi" bindValueTo="$b" />
    <math name="c">⟨$l, $m⟩</math>
    <mathInput name="ci" bindValueTo="$c" />
    <math name="mm">($m)</math>
    `);
            async function tree(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
            }
            async function type(name: string, latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await tree("b")).eqls("x");
            expect(await tree("c")).eqls(["altvector", "a", "b"]);

            await type("bi", "y");
            expect(await tree("b")).eqls("y");
            expect(await tree("bi")).eqls("y");

            await type("ci", "\\langle c, d \\rangle");
            expect(await tree("c")).eqls(["altvector", "c", "d"]);
            expect(await tree("mm")).eqls(["tuple", "c", "d"]);
        },
    );

    it(
        "an input bound to the math types over the value it shows (INTERACTION-1.1)",
        { tags: principle("INTERACTION-1.1", "LISTS-2.9") },
        async () => {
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
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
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
        },
    );

    it(
        "text typed into the math stays as a list in it changes its count, and after a reload (INTERACTION-1.1)",
        { tags: principle("INTERACTION-1.1", "LISTS-2.9") },
        async () => {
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
            let { core, resolvePathToNodeIdx, scoreState } =
                await load(doenetML);
            async function tree(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.value.tree;
            }
            async function type(name: string, latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            async function check(items: number[], last: string) {
                const value =
                    items.length === 0 ? last : ["tuple", ...items, last];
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
        },
    );

    it(
        "other maths built from children take the value without the empty list",
        { tags: principle("LISTS-2.9") },
        async () => {
            const { core, resolvePathToNodeIdx } = await load(`
    <list name="l" />
    <number name="num">($l, 7)</number>
    <function name="f">{$l, x}</function>
    <math name="f2">$$f(2)</math>
    <math name="nested">(<math>($l, 7)</math>, 1)</math>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function stateValues(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }
            expect((await stateValues("num")).value).eq(7);
            expect((await stateValues("f")).formula.tree).eqls(["set", "x"]);
            expect((await stateValues("f2")).value.tree).eqls(["set", 2]);
            expect((await stateValues("nested")).value.tree).eqls([
                "tuple",
                7,
                1,
            ]);
        },
    );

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
                vector: items[0],
                vectorWith7: ["altvector", items[0], 7],
            };
        }
        return {
            tuple: ["tuple", ...items],
            array: ["array", ...items],
            set: ["set", ...items],
            tupleWith7: ["tuple", ...items, 7],
            setWith7: ["set", ...items, 7],
            vector: ["altvector", ...items],
            vectorWith7: ["altvector", ...items, 7],
        };
    }

    for (const source of LIVE_SOURCES) {
        it(
            `${source.name} as its count changes, and after a reload`,
            { tags: principle("LISTS-2.9") },
            async () => {
                const doenetML = `
    <mathInput name="n" prefill="3" />
    ${source.list}
    ${bracketMaths("$l")}
    `;
                let {
                    core,
                    resolvePathToNodeIdx,
                    scoreState,
                    trees,
                    diagnostics,
                } = await load(doenetML);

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
                        n === 0 ? ["$l", "$l", "$l"] : [],
                    );
                }

                await check(3);
                for (const n of [0, 1, 0, 2, 1, 0]) {
                    await setCount(n);
                    await check(n);
                }

                // reloaded with no items, then given one
                await core.saveImmediately();
                ({
                    core,
                    resolvePathToNodeIdx,
                    scoreState,
                    trees,
                    diagnostics,
                } = await load(doenetML, scoreState.state));
                await check(0);
                await setCount(1);
                await check(1);

                // reloaded with one item, then given none
                await core.saveImmediately();
                ({
                    core,
                    resolvePathToNodeIdx,
                    scoreState,
                    trees,
                    diagnostics,
                } = await load(doenetML, scoreState.state));
                await check(1);
                await setCount(0);
                await check(0);
            },
        );
    }
});
