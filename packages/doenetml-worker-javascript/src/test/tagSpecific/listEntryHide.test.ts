import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A hidden entry of any list (LISTS-1.5 and LISTS-2.7 of the principles, #2265). Every
 * list follows one rule:
 * 1. an entry carries its source's own `hide` (`$l[k].hide`), never the
 *    list's;
 * 2. `$l[k].hidden` is true when the entry's `hide` is, or the list is hidden;
 * 3. a hidden entry is not drawn, so it is not in the text of what holds it,
 *    but it still counts for indices and wherever the list is read as a
 *    value (`<math>($l)</math>`);
 * 4. a reference to the entry (`$l[k]`), or to the whole list (`$l`), keeps
 *    the entry hidden; an entry referenced on its own and made hidden only
 *    by the list's own `hide` is shown (INHERITANCE-2.4), while a reference to the
 *    whole of a hidden list is hidden with it (INHERITANCE-2.4).
 */
describe("A hidden entry of a list @group4", async () => {
    /**
     * The types of what `name` draws, in order, leaving out what it does not
     * draw (`childrenInstructions`).
     */
    async function drawnIn(
        core: any,
        resolvePathToNodeIdx: any,
        name: string,
    ): Promise<string[]> {
        const rendererState =
            core.core.rendererInstructionBuilder.rendererState;
        return rendererState[
            await resolvePathToNodeIdx(name)
        ].childrenInstructions
            .filter((child: any) => typeof child === "object" && child)
            .map((child: any) => child.componentType);
    }

    async function textsOf(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: Record<string, string> = {};
        for (const name of names) {
            texts[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return texts;
    }

    /**
     * Each list written with its first entry's source hidden, with the type
     * its entries are drawn as, the text of the list without that entry, and
     * the text of `<math>($l)</math>`, which includes it.
     */
    const lists = [
        {
            list: `<mathList name="l"><math hide>1</math><math>2</math></mathList>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<numberList name="l"><number hide>1</number><number>2</number></numberList>`,
            drawnAs: "number",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<textList name="l"><text hide>a</text><text>b</text></textList>`,
            drawnAs: "text",
            shown: "b",
        },
        {
            list: `<booleanList name="l"><boolean hide>true</boolean><boolean>false</boolean></booleanList>`,
            drawnAs: "boolean",
            shown: "false",
        },
        {
            list: `<intervalList name="l"><interval hide>(1,2)</interval><interval>(3,4)</interval></intervalList>`,
            drawnAs: "interval",
            shown: "(3, 4)",
        },
        {
            list: `<tupleList name="l"><math hide>(1,2)</math><math>(3,4)</math></tupleList>`,
            drawnAs: "math",
            shown: "(3, 4)",
            value: "(1, 2), (3, 4)",
        },
        {
            list: `<pointList name="l"><point hide>(1,2)</point><point>(3,4)</point></pointList>`,
            drawnAs: "point",
            graphical: true,
            value: "(1, 2), (3, 4)",
        },
        {
            list: `<vectorList name="l"><vector hide>(1,2)</vector><vector>(3,4)</vector></vectorList>`,
            drawnAs: "vector",
            graphical: true,
        },
        {
            list: `<mathList name="l">$h1 $h2</mathList>`,
            setup: `<math name="h1" hide>1</math><math name="h2">2</math>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<numberList name="l"><sort><number hide>1</number><number>2</number></sort></numberList>`,
            drawnAs: "number",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<numberList name="l"><group><number hide>1</number><number>2</number></group></numberList>`,
            drawnAs: "number",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<mathList name="l"><mathList><math hide>1</math></mathList><math>2</math></mathList>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<sort name="l"><number hide>1</number><number>2</number></sort>`,
            drawnAs: "number",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<sort name="l">$l0</sort>`,
            setup: `<mathList name="l0"><math hide>1</math><math>2</math></mathList>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<collect name="l" from="$s" componentType="number" />`,
            setup: `<section name="s"><number hide>1</number><number>2</number></section>`,
            drawnAs: "number",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<collect name="l" from="$s" componentType="point" />`,
            setup: `<graph name="s"><point hide>(1,2)</point><point>(3,4)</point></graph>`,
            drawnAs: "point",
            graphical: true,
        },
        {
            list: `<mathList name="l" copy="$l0" />`,
            setup: `<mathList name="l0"><math hide>1</math><math>2</math></mathList>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        {
            list: `<mathList name="l" extend="$l0" />`,
            setup: `<mathList name="l0"><math hide>1</math><math>2</math></mathList>`,
            drawnAs: "math",
            shown: "2",
            value: "1, 2",
        },
        // A `<group asList>` is not here: an index after a `<group>` names
        // nothing (NAMES-1.3), so it has no entries `$l[k]`; it is tested below.
    ];

    for (const { list, setup, drawnAs, shown, value, graphical } of lists) {
        it(list, { tags: ["internal"] }, async () => {
            const holder = graphical ? "graph" : "p";
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>${setup ?? ""}</setup>
    <${holder} name="direct">${list}</${holder}>
    <${holder} name="ref">$l</${holder}>
    <${holder} name="entry">$l[1] $l[2]</${holder}>
    <p name="props">$l[1].hide $l[1].hidden $l[2].hide $l[2].hidden $l.hide</p>
    ${value ? `<math name="value">($l)</math>` : ""}
    `,
            });

            // drawn, directly and by a reference to the list or its entries
            for (const name of ["direct", "ref", "entry"]) {
                expect(
                    await drawnIn(core, resolvePathToNodeIdx, name),
                    name,
                ).eqls([drawnAs]);
            }
            if (shown !== undefined) {
                expect(
                    await textsOf(core, resolvePathToNodeIdx, [
                        "direct",
                        "ref",
                    ]),
                ).eqls({ direct: shown, ref: shown });
            }

            // the entry carries its source's `hide`; the list's own is false
            expect(
                (await textsOf(core, resolvePathToNodeIdx, ["props"])).props,
            ).eq("true true false false false");

            // a value position counts the hidden entry: a math takes the
            // list in brackets (LISTS-2.9), as outside them it is a mismatch (LISTS-1.7)
            if (value) {
                expect(
                    (await textsOf(core, resolvePathToNodeIdx, ["value"]))
                        .value,
                ).eq(`(${value})`);
            }
        });
    }

    it(
        "a hidden child of a group shown as a list is not drawn, and an index after the group names nothing",
        { tags: [...principle("LISTS-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="direct"><group name="l" asList><number hide>1</number><number>2</number></group></p>
    <p name="ref">$l</p>
    <p name="entry">$l[1] $l[2]</p>
    <math name="value">$l</math>
    `,
            });

            for (const name of ["direct", "ref"]) {
                expect(
                    await drawnIn(core, resolvePathToNodeIdx, name),
                    name,
                ).eqls(["number"]);
            }
            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "direct",
                    "ref",
                    "entry",
                    "value",
                ]),
            ).eqls({ direct: "2", ref: "2", entry: "＿ ＿", value: "1, 2" });
            expect(
                getDiagnosticsByType(core).warnings.map((w) => [
                    w.code,
                    w.args?.reference,
                ]),
            ).eqls([
                ["doenet-w0188", "$l[1]"],
                ["doenet-w0188", "$l[2]"],
            ]);
        },
    );

    it(
        "a hidden list hides its entries, but not a reference to an entry, whose `hide` is its source's",
        { tags: [...principle("INHERITANCE-2.4", "LISTS-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="s"><number>1</number><number>2</number></section>
    <p name="direct">
      <mathList name="ml" hide>1 2</mathList>
      <sort name="st" hide>2 1</sort>
      <collect name="c" hide from="$s" componentType="number" />
    </p>
    <p name="entries">$ml[1] $st[1] $c[1]</p>
    <p name="props">$ml[1].hide $ml[1].hidden $st[1].hide $st[1].hidden $c[1].hide $c[1].hidden $c[2].hide</p>
    `,
            });

            expect(await drawnIn(core, resolvePathToNodeIdx, "direct")).eqls(
                [],
            );
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["entries", "props"]),
            ).eqls({
                entries: "1 1 1",
                props: "false true false true false true false",
            });
        },
    );

    it(
        "an entry hidden by an attribute that changes is drawn as it changes",
        { tags: [...principle("LISTS-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <p name="p"><numberList name="nl"><number hide="$h">1</number><number>2</number></numberList></p>
    <graph name="g"><pointList name="pl"><point hide="$h">(1,2)</point><point>(3,4)</point></pointList></graph>
    <p name="props">$nl[1].hide $pl[1].hide</p>
    `,
            });

            expect(await drawnIn(core, resolvePathToNodeIdx, "p")).eqls([
                "number",
                "number",
            ]);
            expect(await drawnIn(core, resolvePathToNodeIdx, "g")).eqls([
                "point",
                "point",
            ]);
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p", "props"]),
            ).eqls({
                p: "1, 2",
                props: "false false",
            });

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await drawnIn(core, resolvePathToNodeIdx, "p")).eqls([
                "number",
            ]);
            expect(await drawnIn(core, resolvePathToNodeIdx, "g")).eqls([
                "point",
            ]);
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p", "props"]),
            ).eqls({
                p: "2",
                props: "true true",
            });
        },
    );

    it(
        "an entry of a generated list has no `hide` of its own",
        { tags: principle("LISTS-1.5") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence name="s" from="1" to="2" /></p>
    <p name="props">$s[1].hide $s[1].hidden</p>
    `,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p", "props"]),
            ).eqls({
                p: "1, 2",
                props: "false false",
            });
        },
    );
    it(
        "a hidden entry is left out of the text of a choice holding the list",
        { tags: principle("LISTS-1.5") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <textList name="tl"><text hide="$h">a</text><text>b</text></textList>
    <collect name="cr" hide="false" from="$s" componentType="text" />
    <section name="s"><text hide>x</text><text>y</text></section>
    <textList name="hl" hide><text>u</text></textList>
    <choiceInput name="ci" inline>
        <choice>$tl</choice>
        <choice>$cr</choice>
        <choice>$hl[1]</choice>
    </choiceInput>
    `,
            });

            const choiceTexts = async () =>
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx("ci")
                ].stateValues.choiceTexts;

            // a `<collect hide="false">` does not show an entry whose source is
            // hidden (LISTS-1.5), and an entry hidden only by its list is shown by
            // `$hl[1]`
            expect(await choiceTexts()).eqls(["a, b", "y", "u"]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await choiceTexts()).eqls(["b", "y", "u"]);
        },
    );

    it(
        "an unlinked copy of an entry keeps the `hide` it was made with through a reload",
        { tags: principle("COPIES-1.2", "LISTS-1.5") },
        async () => {
            // The copies are made while their sources are shown (hidden, for
            // the third entries); the reader then flips each source, by an
            // attribute (`hide="$b"`) or by writing its `hide` (`bindValueTo`),
            // saves and reloads. Made again from the flipped sources, each copy
            // must still take the snapshot it was made with (COPIES-1.2).
            const doenetML = `
    <booleanInput name="b" />
    <booleanInput name="a" prefill="true" />
    <booleanInput name="bP" bindValueTo="$P2.hide" />
    <booleanInput name="bM" bindValueTo="$m2.hide" />
    <booleanInput name="bN" bindValueTo="$n2.hide" />
    <graph><pointList name="pl"><point hide="$b">(1,2)</point><point name="P2">(3,4)</point><point hide="$a">(5,6)</point></pointList></graph>
    <p><mathList name="ml"><math hide="$b">x</math><math name="m2">y</math><math hide="$a">z</math></mathList></p>
    <section name="s"><number hide="$b">1</number><number name="n2">2</number><number hide="$a">3</number></section>
    <collect name="c" from="$s" componentType="number" />
    <graph><point copyWithState="$pl[1]" name="p1" /><point copyWithState="$pl[2]" name="p2" /><point copyWithState="$pl[3]" name="p3" /></graph>
    <p><math copyWithState="$ml[1]" name="m1c" /><math copyWithState="$ml[2]" name="m2c" /><math copyWithState="$ml[3]" name="m3c" /></p>
    <p><number copyWithState="$c[1]" name="c1" /><number copyWithState="$c[2]" name="c2" /><number copyWithState="$c[3]" name="c3" /></p>
    `;
            const copies = [
                "p1",
                "p2",
                "p3",
                "m1c",
                "m2c",
                "m3c",
                "c1",
                "c2",
                "c3",
            ];
            const made = [
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                true,
            ];
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            const hides = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const values: boolean[] = [];
                for (const name of copies) {
                    values.push(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.hide,
                    );
                }
                return values;
            };
            const setAll = async (value: boolean) => {
                for (const name of ["b", "bP", "bM", "bN"]) {
                    await updateBooleanInputValue({
                        boolean: value,
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                }
                await updateBooleanInputValue({
                    boolean: !value,
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
            };

            expect(await hides()).eqls(made);
            await setAll(true);
            expect(await hides()).eqls(made);

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(await hides()).eqls(made);

            await setAll(false);
            expect(await hides()).eqls(made);
        },
    );
});

/**
 * A parent that reads its children while ignoring its own hiding (a
 * `<choice>`'s text, the child an `<li>` leads with) counts a child exactly
 * when the child would be drawn if the parent were shown (LISTS-1.5, #2375). So
 * for each content, the choice's text is the text of a `<p>` holding the
 * same content, and an `<li>` holding it leads with the content's first
 * component only when the `<p>` draws it, and otherwise with the string ` r`.
 */
describe("What a parent ignoring its own hiding counts of a list @group4", async () => {
    const contents = [
        { content: `<textList hide>q</textList> r`, text: " r" },
        { content: `<group hide><text>q</text></group> r`, text: " r" },
        // a reference to a hidden list or group is hidden with it (INHERITANCE-2.4)
        { content: `$tl r`, text: " r" },
        { content: `$g r`, text: " r" },
        // an entry referenced on its own is shown when only the list is
        // hidden (LISTS-1.5 rule 4), and an `extend` of a hidden list is hidden
        { content: `$tl[1] r`, text: "q r" },
        { content: `<textList extend="$tl"/> r`, text: " r" },
        {
            content: `<group hide><textList>q</textList></group> r`,
            text: " r",
        },
        // and so is a reference to a hidden `<collect>`
        { content: `$c r`, text: " r" },
        {
            content: `<collect hide componentType="text" from="$s"/> r`,
            text: " r",
        },
        { content: `<textList><text hide>q</text></textList> r`, text: " r" },
        { content: `<sequence hide from="1" to="2"/> r`, text: " r" },
        {
            content: `<group hide><sequence from="1" to="2"/></group> r`,
            text: " r",
        },
        { content: `$seq r`, text: " r" },
        {
            content: `<numberList hide><number>1</number></numberList> r`,
            text: " r",
        },
        { content: `<mathList hide>x</mathList> r`, text: " r" },
        { content: `<booleanList hide>true</booleanList> r`, text: " r" },
        { content: `<sort hide>2 1</sort> r`, text: " r" },
        { content: `<pointList hide>(1,2)</pointList> r`, text: " r" },
        {
            content: `<sampleRandomNumbers hide numSamples="2"/> r`,
            text: " r",
        },
        {
            content: `<group hide><cumulativeSum>1 2</cumulativeSum></group> r`,
            text: " r",
        },
        // a `<repeatForSequence>` whose template is one value is a list
        {
            content: `<group hide><repeatForSequence from="1" to="2" valueName="v"><point>($v,1)</point></repeatForSequence></group> r`,
            text: " r",
        },
        { content: `$rs r`, text: " r" },
    ];

    for (const { content, text } of contents) {
        it(content, { tags: ["internal"] }, async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
      <textList name="tl" hide>q</textList>
      <section name="s"><text>q</text></section>
      <group name="g" hide><text>q</text></group>
      <sequence name="seq" hide from="1" to="2"/>
      <repeatForSequence name="rs" hide from="1" to="2" valueName="v">$v</repeatForSequence>
    </setup>
    <collect name="c" hide componentType="text" from="$s"/>
    <choiceInput><choice name="ch">${content}</choice></choiceInput>
    <p name="p">${content}</p>
    <ol><li name="li">${content}</li></ol>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const stateValues = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;

            expect((await stateValues("p")).text).eq(text);
            expect((await stateValues("ch")).text).eq(text);
            expect(
                (await stateValues("li")).childrenToRenderInlineForListItem.map(
                    (child: any) => child.componentType,
                ),
            ).eqls(text === " r" ? [] : [text === "q r" ? "text" : "number"]);
        });
    }

    it(
        "a list's `hide` that changes changes what the choice counts",
        { tags: principle("LISTS-1.5") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <choiceInput><choice name="ch"><numberList hide="$h">1 2</numberList> r</choice></choiceInput>
    `,
            });

            const choiceText = async () =>
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx("ch")
                ].stateValues.text;

            expect(await choiceText()).eq("1, 2 r");

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await choiceText()).eq(" r");

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await choiceText()).eq("1, 2 r");
        },
    );
});

/**
 * Content hidden on its own inside another list: a hidden inner list, or a
 * hidden composite (`<group>`, `<collect>`, `<sequence>`) between an entry's
 * source and the outer list. That `hide` hides a container of the entry's
 * source, as the outer list's own `hide` does (LISTS-1.5 rule 4, INHERITANCE-2.4; #2390):
 * the entry is not drawn in the outer list and is `hidden`, but its `hide`
 * is still its source's own, so `$l[1]` placed elsewhere is shown. A
 * reference to the whole list (`$l`), which holds that container, leaves
 * the entry out, and a `<choice>` holding the same content counts what the
 * `<p>` draws.
 */
describe("Hidden content nested inside a list @group4", async () => {
    const contents = [
        {
            list: `<textList name="l"><textList hide>q</textList> r</textList>`,
            shown: "r",
            first: "q",
        },
        {
            list: `<numberList name="l"><group hide><number>1</number></group><number>2</number></numberList>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<textList name="l"><collect hide componentType="text" from="$s"/> r</textList>`,
            shown: "r",
            first: "q",
        },
        {
            list: `<numberList name="l"><sequence hide from="1" to="2"/> 3</numberList>`,
            shown: "3",
            first: "1",
        },
        {
            list: `<sort name="l"><group hide><number>1</number></group><number>2</number></sort>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<shuffle name="l"><group hide><number>1</number></group></shuffle>`,
            shown: "",
            first: "1",
        },
        {
            list: `<sort name="l"><textList hide>q</textList><text>r</text></sort>`,
            shown: "r",
            first: "q",
        },
        // A `<sort>` or `<shuffle>` that stays a composite (#2394): mixed
        // entry types, another composite child, a group with another
        // attribute.
        {
            list: `<sort name="l"><group hide><number>1</number></group><math>2</math></sort>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<sort name="l"><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></sort>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<sort name="l"><group hide styleNumber="2"><number>1</number></group><number>2</number></sort>`,
            shown: "2",
            first: "1",
        },
        // the variant whose order puts the hidden entry first
        {
            list: `<shuffle name="l"><group hide><number>1</number></group><math>2</math></shuffle>`,
            shown: "2",
            first: "1",
            variant: 2,
        },
        {
            list: `<shuffle name="l"><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></shuffle>`,
            shown: "2",
            first: "1",
            variant: 2,
        },
        {
            list: `<shuffle name="l"><group hide styleNumber="2"><number>1</number></group><number>2</number></shuffle>`,
            shown: "2",
            first: "1",
            variant: 2,
        },
        // An entry of a list hidden inside the composite. Its replacement is
        // a reference to the entry, whose `.hide` and `.hidden` read
        // through `$l[1]` are the entry's (#2480).
        {
            list: `<sort name="l"><group hide><numberList>1</numberList></group><math>2</math></sort>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<sort name="l"><numberList hide>1</numberList><math>2</math></sort>`,
            shown: "2",
            first: "1",
        },
        {
            list: `<shuffle name="l"><numberList hide>1</numberList><math>2</math></shuffle>`,
            shown: "2",
            first: "1",
            variant: 2,
        },
    ];

    for (const { list, shown, first, variant } of contents) {
        it(list, { tags: principle("INHERITANCE-2.4") }, async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                requestedVariantIndex: variant,
                doenetML: `
    <setup><section name="s"><text>q</text></section></setup>
    <p name="p">${list}</p>
    <p name="entry">$l[1]</p>
    <p name="whole">$l</p>
    <group name="g">$l</group>
    <p name="viaGroup">$g</p>
    <p name="props">$l[1].hide $l[1].hidden</p>
    <choiceInput><choice name="ch">${list.replace(` name="l"`, "")}</choice></choiceInput>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const text = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text;

            expect(await text("p")).eq(shown);
            expect(await text("entry")).eq(first);
            // A reference to the whole list reproduces its content, the
            // hidden container included.
            expect(await text("whole")).eq(shown);
            // and so does a reference to a group holding that reference
            expect(await text("viaGroup")).eq(shown);
            expect(await text("props")).eq("false true");
            expect(await text("ch")).eq(shown);
        });
    }

    it(
        "a copy or extend of a list keeps the hidden content inside it hidden, while its own `hide` decides for the list",
        { tags: principle("LISTS-1.5") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="hl" hide>1 2</mathList>
    <mathList name="l"><mathList hide>1</mathList> 2</mathList>
    <p name="copyShown"><mathList copy="$hl" hide="false" /></p>
    <p name="extendShown"><mathList extend="$hl" hide="false" /></p>
    <p name="copyHidden"><mathList copy="$hl" /></p>
    <p name="copyNested"><mathList copy="$l" /></p>
    <p name="extendNested"><mathList extend="$l" /></p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const texts: Record<string, string> = {};
            for (const name of [
                "copyShown",
                "extendShown",
                "copyHidden",
                "copyNested",
                "extendNested",
            ]) {
                texts[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.text;
            }
            expect(texts).eqls({
                copyShown: "1, 2",
                extendShown: "1, 2",
                copyHidden: "",
                copyNested: "2",
                extendNested: "2",
            });
        },
    );

    it(
        "a hidden group around children of a sort is still sorted with them, and shows as its `hide` changes",
        { tags: principle("LISTS-1.5") },
        async () => {
            // A group of one stands for its component in a sort (LISTS-2.5); a
            // group of several would be an error.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <p name="p"><sort name="l"><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><number>4</number></group><number>1</number></sort></p>
    <p name="entries">$l[1] $l[2] $l[3] $l[4]</p>
    <math name="value">($l)</math>
    `,
            });

            const texts = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const texts: Record<string, string> = {};
                for (const name of ["p", "entries", "value"]) {
                    texts[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.text;
                }
                return texts;
            };

            expect(await texts()).eqls({
                p: "1, 2, 3, 4",
                entries: "1 2 3 4",
                value: "(1, 2, 3, 4)",
            });

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await texts()).eqls({
                p: "1, 3",
                entries: "1 2 3 4",
                value: "(1, 2, 3, 4)",
            });
        },
    );
    it(
        "an entry of a list in a sort or shuffle that stays a composite has the entry's properties",
        { tags: principle("LISTS-1.5") },
        async () => {
            // Each entry of the lists is replaced by a reference to it
            // (`listEntryReplacement`), whose properties are the entry's
            // (#2480): `hide` is the entry's own, and `hidden` is also true while
            // the list holding it is hidden. The `<number>` beside the
            // `<mathList>`s keeps each a composite.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <p><sort name="s"><mathList hide="$h">1 3</mathList><mathList><math hide>2</math></mathList><number>7</number></sort></p>
    <p><shuffle name="sh"><mathList hide="$h">1</mathList><number>7</number></shuffle></p>
    <p name="sort">$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden $s[3].hide $s[3].hidden</p>
    <p name="values">$s[1].value $s[2].text $s[3].latex $s[4].hidden</p>
    <p name="shuffle1">$sh[1] $sh[1].hide $sh[1].hidden</p>
    <p name="shuffle2">$sh[2] $sh[2].hide $sh[2].hidden</p>
    `,
            });

            const texts = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const texts: Record<string, string> = {};
                for (const name of ["sort", "values", "shuffle1", "shuffle2"]) {
                    texts[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.text;
                }
                return [
                    texts.sort,
                    texts.values,
                    // the shuffled entries, in an order that is not checked
                    [texts.shuffle1, texts.shuffle2].sort(),
                ];
            };

            expect(await texts()).eqls([
                "false false true true false false",
                "1 2 3 false",
                ["1 false false", "7 false false"],
            ]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await texts()).eqls([
                "false true true true false true",
                "1 2 3 false",
                ["1 false true", "7 false false"],
            ]);
        },
    );

    it(
        "a property an entry of a list in a sort that stays a composite does not have is reported",
        { tags: principle("LISTS-1.5") },
        async () => {
            // The entry's own properties are read on the list (#2480); one it
            // does not have is not, and is reported as for any referent.
            const doenetML = `
    <p><sort name="s"><mathList>3 1</mathList><number>7</number></sort></p>
    <p name="p">[$s[1].bogus][$s[1].hide]</p>
    `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[＿][false]");
            expect(
                besideTypedListTagDeprecations(
                    getDiagnosticsByType(core).warnings,
                    doenetML,
                ).map((w) => w.message),
            ).eqls(["No referent found for reference: `$s[1].bogus`"]);
        },
    );

    it(
        "a hidden group inside a sort that stays a composite hides its entries as its `hide` and the order change",
        { tags: principle("LISTS-1.5") },
        async () => {
            // The `<math>` among `<number>`s keeps the sort a composite (#2394).
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <mathInput name="mi" prefill="5" />
    <p name="p"><sort name="l"><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><math>4</math></group><number>$mi</number></sort></p>
    <p name="entries">$l[1] $l[2] $l[3] $l[4]</p>
    <p name="whole">$l</p>
    <choiceInput><choice name="ch"><sort><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><math>4</math></group><number>$mi</number></sort></choice></choiceInput>
    `,
            });

            const texts = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const texts: Record<string, string> = {};
                for (const name of ["p", "entries", "whole", "ch"]) {
                    texts[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.text;
                }
                return texts;
            };
            const setH = async (value: boolean) =>
                updateBooleanInputValue({
                    boolean: value,
                    componentIdx: await resolvePathToNodeIdx("h"),
                    core,
                });
            const setMi = async (latex: string) =>
                updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });

            expect(await texts()).eqls({
                p: "2, 3, 4, 5",
                entries: "2 3 4 5",
                whole: "2, 3, 4, 5",
                ch: "2, 3, 4, 5",
            });

            await setH(true);
            expect(await texts()).eqls({
                p: "3, 5",
                entries: "2 3 4 5",
                whole: "3, 5",
                ch: "3, 5",
            });

            // moved to the front, past the hidden entries
            await setMi("1");
            expect(await texts()).eqls({
                p: "1, 3",
                entries: "1 2 3 4",
                whole: "1, 3",
                ch: "1, 3",
            });

            // moved to the back again
            await setMi("10");
            expect(await texts()).eqls({
                p: "3, 10",
                entries: "2 3 4 10",
                whole: "3, 10",
                ch: "3, 10",
            });

            await setH(false);
            expect(await texts()).eqls({
                p: "2, 3, 4, 10",
                entries: "2 3 4 10",
                whole: "2, 3, 4, 10",
                ch: "2, 3, 4, 10",
            });
        },
    );
    it(
        "a sort that stays a composite keeps hiding its entries through a reload",
        { tags: principle("LISTS-1.5") },
        async () => {
            const doenetML = `
    <booleanInput name="h" />
    <mathInput name="mi" prefill="5" />
    <p name="p"><sort name="l"><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><math>4</math></group><number>$mi</number></sort></p>
    <p name="entries">$l[1] $l[2] $l[3] $l[4]</p>
    <p name="whole">$l</p>
    `;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            const texts = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const texts: Record<string, string> = {};
                for (const name of ["p", "entries", "whole"]) {
                    texts[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.text;
                }
                return texts;
            };

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await texts()).eqls({
                p: "1, 3",
                entries: "1 2 3 4",
                whole: "1, 3",
            });

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(await texts()).eqls({
                p: "1, 3",
                entries: "1 2 3 4",
                whole: "1, 3",
            });

            await updateMathInputValue({
                latex: "10",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await texts()).eqls({
                p: "3, 10",
                entries: "2 3 4 10",
                whole: "3, 10",
            });

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(await texts()).eqls({
                p: "2, 3, 4, 10",
                entries: "2 3 4 10",
                whole: "2, 3, 4, 10",
            });
        },
    );
});

/**
 * A `<sort>` or `<shuffle>` that stays a composite (#2394), placed inside a
 * hidden container. Inside a hidden composite (`<group hide>`,
 * `<conditionalContent hide>`), its entries count as hidden, as those of a
 * list inside one do, so a reference to the whole sort placed elsewhere
 * draws nothing. Inside a hidden `<p>` or `<section>`, or in `<setup>`, it
 * draws the entries. A reference to an entry placed elsewhere is shown
 * either way.
 */
describe("A sort that stays a composite inside a hidden container @group4", async () => {
    const sort = `<sort name="l"><number>1</number><math>2</math></sort>`;
    const shuffle = `<shuffle name="l"><number>1</number><math>2</math></shuffle>`;
    const contents = [
        { content: `<group hide>${sort}</group>`, drawn: false },
        { content: `<group hide>${shuffle}</group>`, drawn: false },
        {
            content: `<conditionalContent hide><case condition="true">${sort}</case></conditionalContent>`,
            drawn: false,
        },
        { content: `<p hide>${sort}</p>`, drawn: true },
        { content: `<section hide>${sort}</section>`, drawn: true },
        { content: `<setup>${sort}</setup>`, drawn: true },
    ];

    for (const { content, drawn } of contents) {
        it(content, async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                requestedVariantIndex: 1,
                doenetML: `
    ${content}
    <p name="whole">$l</p>
    <p name="entries">$l[1] $l[2]</p>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const text = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text;
            const entries = await text("entries");
            expect(await text("whole")).eq(
                drawn ? entries.split(" ").join(", ") : "",
            );
            expect(entries.split(" ").sort()).eqls(["1", "2"]);
        });
    }
});
