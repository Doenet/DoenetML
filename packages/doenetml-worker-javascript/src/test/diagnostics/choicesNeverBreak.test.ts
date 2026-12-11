import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Load `doenetML` and return the named component's selection, the text of
 * the named `<p>`s, the codes of the errors and infos, and the variant the
 * document generated, JSON round-tripped as a host that saves it would pass
 * it back.
 */
async function load({
    doenetML,
    requestedVariantIndex,
    requestedVariant,
    initialState,
    selection = "s",
    variable = "selectedValues",
    paragraphs = [],
}: {
    doenetML: string;
    requestedVariantIndex?: number;
    requestedVariant?: Record<string, any>;
    initialState?: string;
    selection?: string;
    variable?: "selectedIndices" | "selectedValues";
    paragraphs?: string[];
}) {
    const { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
        requestedVariantIndex,
        requestedVariant,
        initialState,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    // a selection in error at load is an `_error`, which selects nothing
    const selectionState =
        stateVariables[await resolvePathToNodeIdx(selection)]?.stateValues ??
        {};
    const selected = selectionState[variable];
    const numToSelect = selectionState.numToSelect;
    const texts: Record<string, string> = {};
    for (const name of paragraphs) {
        texts[name] =
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.text;
    }
    const diagnostics = getDiagnosticsByType(core);
    const generatedVariantInfo = JSON.parse(
        JSON.stringify(
            stateVariables[await resolvePathToNodeIdx("_document1")].stateValues
                .generatedVariantInfo,
        ),
    );
    return {
        core,
        resolvePathToNodeIdx,
        scoreState,
        selected,
        numToSelect,
        texts,
        errors: diagnostics.errors.map((d) => d.code),
        infos: diagnostics.infos.map((d) => d.code),
        generatedVariantInfo,
    };
}

/**
 * A select takes the choices a requested variant gives as given, even when
 * they are not what it would choose now, as from a variant saved before the
 * document changed: a select keeps the choices it was made with and never
 * chooses again (#2389 item 1). The document loads.
 */
describe("A requested variant's choices are taken as given @group4", async () => {
    const cases: {
        tag: string;
        before: string;
        after: string;
        variable: "selectedIndices" | "selectedValues";
    }[] = [
        {
            tag: "<select>, numToSelect changed",
            before: `<select name="s" numToSelect="2">a b c d e</select><select name="t">f g</select>`,
            after: `<select name="s" numToSelect="4">a b c d e</select><select name="t">f g</select>`,
            variable: "selectedIndices",
        },
        {
            tag: "<selectFromSequence>, numToSelect changed",
            before: `<selectFromSequence name="s" to="100" numToSelect="2"/><select name="t">f g</select>`,
            after: `<selectFromSequence name="s" to="100" numToSelect="4"/><select name="t">f g</select>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectFromSequence>, a chosen value now excluded",
            before: `<selectFromSequence name="s" to="2"/><select name="t">f g</select>`,
            after: `<selectFromSequence name="s" to="4" exclude="1 2"/><select name="t">f g</select>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectPrimeNumbers>, numToSelect changed",
            before: `<selectPrimeNumbers name="s" numToSelect="2"/><select name="t">f g</select>`,
            after: `<selectPrimeNumbers name="s" numToSelect="4"/><select name="t">f g</select>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectPrimeNumbers>, a chosen value no longer in range",
            before: `<selectPrimeNumbers name="s" from="50" to="100"/><select name="t">f g</select>`,
            after: `<selectPrimeNumbers name="s" from="2" to="20"/><select name="t">f g</select>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectRandomNumbers>, numToSelect changed",
            before: `<selectRandomNumbers name="s" numToSelect="2"/><select name="t">f g</select>`,
            after: `<selectRandomNumbers name="s" numToSelect="4"/><select name="t">f g</select>`,
            variable: "selectedValues",
        },
    ];

    for (const { tag, before, after, variable } of cases) {
        it(tag, { tags: ["internal"] }, async () => {
            for (const requestedVariantIndex of [1, 2, 3]) {
                const original = await load({
                    doenetML: before,
                    requestedVariantIndex,
                    variable,
                });

                const first = await load({
                    doenetML: after,
                    requestedVariant: original.generatedVariantInfo,
                    variable,
                });
                expect(first.errors).eqls([]);
                // the choices it was made with, not new ones
                expect(first.selected).eqls(original.selected);
                // and how many it selected, not the attribute as it is now
                expect(first.numToSelect).eq(original.numToSelect);

                // kept through a reload
                await first.core.saveImmediately();
                const reloaded = await load({
                    doenetML: after,
                    requestedVariant: original.generatedVariantInfo,
                    initialState: first.scoreState.state,
                    variable,
                });
                expect(reloaded.errors).eqls([]);
                expect(reloaded.selected).eqls(original.selected);
                expect(reloaded.numToSelect).eq(original.numToSelect);
            }
        });
    }

    it(
        "a select taking its indices gives the options it picks their subvariants",
        { tags: ["internal"] },
        async () => {
            const before = `<select name="s"><option><selectFromSequence name="a" to="10"/></option><option>b</option></select>`;
            const after = `<select name="s" numToSelect="2"><option><selectFromSequence name="a" to="10" numToSelect="2"/></option><option>b</option></select>`;
            for (const requestedVariantIndex of [1, 2, 3, 4]) {
                const original = await load({
                    doenetML: before,
                    requestedVariantIndex,
                    variable: "selectedIndices",
                });
                const { errors, selected } = await load({
                    doenetML: after,
                    requestedVariant: original.generatedVariantInfo,
                    variable: "selectedIndices",
                });
                expect(errors).eqls([]);
                expect(selected).eqls(original.selected);
            }
        },
    );

    it(
        "choices from the variant the document generated are the same choices",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<select name="s" numToSelect="2">a b c d e</select><selectFromSequence name="t" to="100" numToSelect="3"/>`;
            for (const requestedVariantIndex of [1, 2, 3]) {
                const first = await load({
                    doenetML,
                    requestedVariantIndex,
                    variable: "selectedIndices",
                });
                const specified = await load({
                    doenetML,
                    requestedVariant: first.generatedVariantInfo,
                    variable: "selectedIndices",
                });
                expect(specified.selected).eqls(first.selected);
            }
        },
    );
});

/**
 * A selection that some variant's values keep from being made is an error at
 * load, in every variant, naming the value (D39, CHOICES-2.5): the DoenetML can't
 * show that every choice can be made. When the DoenetML alone decides it, it
 * is the select's own error, in every variant. A failure a value decides
 * that the load-time check doesn't cover (a variant name with no option
 * among options a random index copies) is still a missing selection with an
 * info (DIAGNOSTICS-1.1).
 */
describe("A selection that a value decides can't be made @group4", async () => {
    const variantIndices = [1, 2, 3, 4, 5, 6, 7, 8];

    const valueCases: {
        tag: string;
        doenetML: string;
        code: string;
        variable: "selectedIndices" | "selectedValues";
        made: (selected: any) => boolean;
    }[] = [
        {
            tag: "<selectFromSequence>, a range from another random choice",
            doenetML: `<selectFromSequence name="a" from="1" to="5"/>
<p name="p"><selectFromSequence name="s" from="1" to="$a" numToSelect="3"/></p>`,
            code: "doenet-e0036",
            variable: "selectedValues",
            made: (selected) => selected?.length === 3,
        },
        {
            tag: "<selectPrimeNumbers>, a range from another random choice",
            doenetML: `<selectFromSequence name="a" from="2" to="12"/>
<p name="p"><selectPrimeNumbers name="s" to="$a" numToSelect="3"/></p>`,
            code: "doenet-e0047",
            variable: "selectedValues",
            made: (selected) => selected?.length === 3,
        },
        {
            tag: "<select>, numToSelect from another random choice",
            doenetML: `<selectFromSequence name="a" from="3" to="4"/>
<p name="p"><select name="s" numToSelect="$a">u v w</select></p>`,
            code: "doenet-e0035",
            variable: "selectedIndices",
            made: (selected) => selected?.length > 0,
        },
        {
            tag: "<select> with options for variants, numToSelect from another random choice",
            doenetML: `<variantControl numVariants="4" variantNames="a b c d"/>
<selectFromSequence name="a" from="1" to="2"/>
<p name="p"><select name="s" numToSelect="$a"><option selectForVariants="a b c d">u</option><option selectForVariants="a b c d">v</option></select></p>`,
            code: "doenet-e0032",
            variable: "selectedIndices",
            made: (selected) => selected?.length > 0,
        },
    ];

    for (const { tag, doenetML, code, variable } of valueCases) {
        it(
            `${tag}: an error at load in every variant (CHOICES-2.5)`,
            { tags: [...principle("CHOICES-2.5"), "internal"] },
            async () => {
                for (const requestedVariantIndex of variantIndices) {
                    const { errors, infos, texts } = await load({
                        doenetML,
                        requestedVariantIndex,
                        variable,
                        paragraphs: ["p"],
                    });
                    expect(errors).eqls(["doenet-e0073"]);
                    expect(infos).not.toContain(code);
                    // the rest renders
                    expect(typeof texts.p).eq("string");
                }
            },
        );
    }

    // A `<select>` whose options a random index copies (`$g[$k]`): `k` is 1
    // or 2, and with 2 the copied option is for no variant name, so `a` would
    // have none. Which variants the options are for can't be shown, so it is
    // an error at load in every variant (CHOICES-2.5), never a missing selection
    // with an info (as it was, #2468) and never an error in some variants.
    const noOptionForVariant = (p: string) =>
        `<variantControl numVariants="2" variantNames="a b"/>
<setup><group name="options"><option selectForVariants="a">x</option><option>y</option></group><collect name="g" componentType="option" from="$options"/></setup>
<selectFromSequence name="k" from="1" to="2"/>
${p}`;
    const selectWithNoOption = `<select name="s"><option copy="$g[$k]"/><option selectForVariants="b">z</option></select>`;
    const variantOptionsError =
        "doenet-e0073: DoenetML can't show that `<select>` can always select as written: the option it copies with `$g[$k]` can be a different option in each variant, so a variant may have no option for it, while another option names the variants it is for (`selectForVariants`). Copy an option that the DoenetML decides, or name no variants.";

    it(
        "a <select> whose options a value decides, with options for variants, is an error at load in every variant, and a reference to it is that error",
        { tags: [...principle("CHOICES-2.5"), "internal"] },
        async () => {
            const doenetML = noOptionForVariant(
                `<p name="p">A ${selectWithNoOption} B</p><p name="q">C $s D</p>`,
            );
            for (const requestedVariantIndex of [1, 2, 3, 4, 5, 6]) {
                const { core, infos, texts } = await load({
                    doenetML,
                    requestedVariantIndex,
                    variable: "selectedIndices",
                    paragraphs: ["p", "q"],
                });
                const errors = getDiagnosticsByType(core).errors.map(
                    (d) => `${d.code}: ${d.message}`,
                );
                expect(errors).eqls([variantOptionsError]);
                expect(infos).not.toContain("doenet-e0033");
                // the rest renders
                expect(texts.p.startsWith("A ")).eq(true);
                expect(texts.q.startsWith("C ")).eq(true);
            }

            // with no option for variants, which options it copies decides
            // nothing it is checked for
            const { errors } = await load({
                doenetML: `<setup><group name="options"><option>x</option><option>y</option></group><collect name="g" componentType="option" from="$options"/></setup>
<selectFromSequence name="k" from="1" to="2"/>
<select name="s"><option copy="$g[$k]"/><option>z</option></select>`,
                variable: "selectedIndices",
            });
            expect(errors).eqls([]);
        },
    );

    const literalCases: { tag: string; doenetML: string; code: string }[] = [
        {
            tag: "<select>",
            doenetML: `<select name="s" numToSelect="4">u v w</select>`,
            code: "doenet-e0035",
        },
        {
            tag: "<selectFromSequence>",
            doenetML: `<selectFromSequence name="s" to="2" numToSelect="3"/>`,
            code: "doenet-e0036",
        },
        {
            tag: "<selectPrimeNumbers>",
            doenetML: `<selectPrimeNumbers name="s" to="5" numToSelect="4"/>`,
            code: "doenet-e0047",
        },
        {
            tag: "<selectFromSequence coprime>",
            doenetML: `<selectFromSequence name="s" numToSelect="2" from="2" step="4" coprime/>`,
            code: "doenet-e0042",
        },
        {
            tag: "<select> with options for variants",
            doenetML: `<variantControl numVariants="2" variantNames="a b"/>
<select name="s"><option selectForVariants="a b">u</option><option selectForVariants="a b">v</option></select>`,
            code: "doenet-e0032",
        },
    ];

    // Each failure of a `<selectFromSequence>` found after its range is
    // counted: an error at load when a value from the variant decides it
    // (CHOICES-2.5), the select's own error when the DoenetML does
    const sequenceCases: {
        code: string;
        written: string;
        fromValue: string;
    }[] = [
        {
            code: "doenet-e0041",
            written: `<selectFromSequence name="s" from="0" to="5" numToSelect="2" coprime/>`,
            fromValue: `<selectFromSequence name="a" from="0" to="0"/><selectFromSequence name="s" from="$a" to="5" numToSelect="2" coprime/>`,
        },
        {
            code: "doenet-e0043",
            written: `<selectFromSequence name="s" from="2" to="2" numToSelect="2" withReplacement coprime/>`,
            fromValue: `<selectFromSequence name="a" from="2" to="2"/><selectFromSequence name="s" from="2" to="$a" numToSelect="2" withReplacement coprime/>`,
        },
        {
            code: "doenet-e0044",
            written: `<selectFromSequence name="s" to="3" numToSelect="2" excludeCombinations="(1 2) (2 1) (1 3) (3 1) (2 3)"/>`,
            fromValue: `<selectFromSequence name="a" from="3" to="3"/><selectFromSequence name="s" to="$a" numToSelect="2" excludeCombinations="(1 2) (2 1) (1 3) (3 1) (2 3)"/>`,
        },
        {
            code: "doenet-e0045",
            written: `<selectFromSequence name="s" from="2" to="4" exclude="3" numToSelect="2" coprime/>`,
            fromValue: `<selectFromSequence name="a" from="3" to="3"/><selectFromSequence name="s" from="2" to="4" exclude="$a" numToSelect="2" coprime/>`,
        },
    ];

    for (const { code, written, fromValue } of sequenceCases) {
        it(
            `<selectFromSequence> ${code}: an error at load from a value, its own error when written`,
            { tags: [...principle("CHOICES-2.5"), "internal"] },
            async () => {
                const valued = await load({ doenetML: fromValue });
                expect(valued.errors).eqls(
                    code === "doenet-e0044" ? [code] : ["doenet-e0073"],
                );
                expect(valued.infos).not.toContain(code);
                if (code === "doenet-e0044") {
                    // one combination is left, so the check finds a selection
                    // can be made; the select still rejects it, by excluding
                    // over 70% of them (`doenet-e0044`, left to the select,
                    // #2509 PR 16), and its failure is an error, as every
                    // selection's is
                    expect(valued.selected).eq(null);
                }

                const literal = await load({ doenetML: written });
                expect(literal.errors).eqls([code]);
                expect(literal.infos).not.toContain(code);
            },
        );
    }

    for (const { tag, doenetML, code } of literalCases) {
        it(
            `${tag} written so it can't select is an error in every variant`,
            { tags: [...principle("DIAGNOSTICS-1.1"), "internal"] },
            async () => {
                for (const requestedVariantIndex of [1, 2, 3]) {
                    const { errors, infos } = await load({
                        doenetML,
                        requestedVariantIndex,
                        variable: "selectedIndices",
                    });
                    expect(errors).eqls([code]);
                    expect(infos).not.toContain(code);
                }
            },
        );
    }
});

/**
 * A select that could not select records no choices in its variant: `null`
 * from a `<selectFromSequence>` or `<selectPrimeNumbers>`, `[]` from a
 * `<select>`. That variant is passed back to it on a reload and to a `copy`
 * of it. Neither breaks the document. One that a value from the variant
 * keeps from selecting is an error at load (`load`, CHOICES-2.5), in place of the
 * select, and so is a copy of it, reported once.
 */
describe("A selection that couldn't be made, given back @group4", async () => {
    const cases: {
        tag: string;
        doenetML: string;
        variable: "selectedIndices" | "selectedValues";
        code: string;
        type: "errors" | "load";
    }[] = [
        {
            tag: "<selectFromSequence>, coprime from a value",
            doenetML: `<select name="b"><option><boolean>true</boolean></option></select><selectFromSequence name="s" from="2" to="4" step="2" numToSelect="2" coprime="$b"/>`,
            variable: "selectedValues",
            code: "doenet-e0073",
            type: "load",
        },
        {
            tag: "<selectFromSequence>, exclude from a value",
            doenetML: `<selectFromSequence name="a" from="3" to="3"/><selectFromSequence name="s" to="4" exclude="$a 4" numToSelect="3"/>`,
            variable: "selectedValues",
            code: "doenet-e0073",
            type: "load",
        },
        {
            // the 70% rule, left to the select (#2509 PR 16), whose failure
            // is an error, as every selection's is
            tag: "<selectPrimeNumbers>, combinations excluded from a range from a value",
            doenetML: `<selectFromSequence name="a" from="5" to="5"/><selectPrimeNumbers name="s" to="$a" numToSelect="2" excludeCombinations="(2 3) (3 2) (2 5) (5 2) (3 5)"/>`,
            variable: "selectedValues",
            code: "doenet-e0051",
            type: "errors",
        },
        {
            tag: "<select>, numToSelect from a value",
            doenetML: `<selectFromSequence name="n" from="3" to="3"/><select name="s" numToSelect="$n">a b</select>`,
            variable: "selectedIndices",
            code: "doenet-e0073",
            type: "load",
        },
        {
            tag: "<selectFromSequence>, coprime with every value sharing a factor, written",
            doenetML: `<selectFromSequence name="s" from="2" to="6" exclude="3 5" numToSelect="2" coprime/>`,
            variable: "selectedValues",
            code: "doenet-e0045",
            type: "errors",
        },
        {
            tag: "<selectFromSequence>, coprime with every value sharing a factor, from a value",
            doenetML: `<selectFromSequence name="a" from="3" to="3"/><selectFromSequence name="s" from="2" to="6" exclude="$a 5" numToSelect="2" coprime/>`,
            variable: "selectedValues",
            code: "doenet-e0073",
            type: "load",
        },
        {
            tag: "<select>, written so it can't select",
            doenetML: `<select name="s" numToSelect="3">a b</select>`,
            variable: "selectedIndices",
            code: "doenet-e0035",
            type: "errors",
        },
    ];

    for (const { tag, doenetML, variable, code, type } of cases) {
        it(`${tag}, reloaded`, { tags: ["internal"] }, async () => {
            const first = await load({ doenetML, variable });
            expect(first[type === "load" ? "errors" : type]).toContain(code);
            const reloaded = await load({
                doenetML,
                requestedVariant: first.generatedVariantInfo,
                variable,
            });
            expect(reloaded.errors).eqls(first.errors);
            expect(reloaded.infos).eqls(first.infos);
            expect(reloaded.numToSelect).eq(first.numToSelect);
        });

        it(`${tag}, copied`, { tags: ["internal"] }, async () => {
            const tagName = doenetML.match(/<(select\w*) name="s"/)![1];
            const { errors, infos } = await load({
                doenetML: `${doenetML}<${tagName} copy="$s" name="c"/>`,
                selection: "c",
                variable,
            });
            // an error at load is one error, which the copy is too; the
            // select's own error is the copy's too, a select of its own
            expect(errors.filter((c) => c === code).length).eq(
                type === "load" ? 1 : 2,
            );
            expect(infos).not.toContain(code);
        });
    }
});

/**
 * Errors decided by the DoenetML aren't hidden, or made to appear, by a value
 * or the variant (DIAGNOSTICS-1.1).
 */
describe("Errors the DoenetML decides, beside ones a value decides @group4", async () => {
    it(
        "a variant name with no option is an error in every variant, whatever numToSelect a value gives",
        { tags: principle("CHOICES-2.5", "DIAGNOSTICS-1.1") },
        async () => {
            // `n` is 1 or 2. With 2, the count for `a` doesn't match, which
            // makes the select an error at load in every variant (CHOICES-2.5), so
            // `b` having no option is never left to show in some variants only.
            const doenetML = `<variantControl numVariants="2" variantNames="a b"/>
<selectFromSequence name="n" from="1" to="2"/>
<p name="p"><select name="s" numToSelect="$n"><option selectForVariants="a">u</option></select></p>`;
            const counts = new Set<number>();
            for (const requestedVariantIndex of [1, 2, 3, 4, 5, 6]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                counts.add(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .selectedValues[0],
                );
                const errors = getDiagnosticsByType(core).errors.map(
                    (d) => d.code,
                );
                expect(errors).eqls(["doenet-e0073"]);
            }
            // both counts occur across these variants
            expect([...counts].sort()).eqls([1, 2]);
        },
    );

    it(
        "coprime values that random draws rarely find are found in every variant (CHOICES-2.4)",
        { tags: [...principle("CHOICES-2.4"), "internal"] },
        async () => {
            // 1 and the even numbers to 2002: a coprime pair must include 1,
            // which 200 random draws miss in some variants, so those variants
            // draw among the coprime pairs exactly
            const exclude = [...Array(1000).keys()]
                .map((i) => 2 * i + 3)
                .join(" ");
            const doenetML = `<selectFromSequence name="s" from="1" to="2002" exclude="${exclude}" numToSelect="2" coprime/>`;
            const pairs = new Set<string>();
            for (const requestedVariantIndex of [1, 2, 3, 4, 5, 6, 7, 8]) {
                const { errors, infos, selected } = await load({
                    doenetML,
                    requestedVariantIndex,
                });
                expect(errors).eqls([]);
                // only that the number of variants can't be counted
                // (`doenet-i0026`), which `coprime` always gives
                expect(infos).eqls(["doenet-i0026"]);
                expect(selected).toHaveLength(2);
                expect(selected).toContain(1);
                pairs.add(JSON.stringify(selected));
            }
            // a draw, not the same pair each time
            expect(pairs.size).gt(1);
        },
    );

    it(
        "coprime values rare among very many combinations are found quickly",
        { tags: ["internal"] },
        async () => {
            // 1 and the even numbers to 2000, three at a time: about 10^9
            // combinations, of which only those holding 1 are coprime. Going
            // through them all would not finish; they are counted instead.
            const doenetML = `<sequence name="odds" from="3" to="1999" step="2" hide/>
<selectFromSequence name="s" from="1" to="2000" exclude="$odds" numToSelect="3" coprime/>`;
            for (const requestedVariantIndex of [1, 2, 3, 4]) {
                const { errors, selected } = await load({
                    doenetML,
                    requestedVariantIndex,
                });
                expect(errors).eqls([]);
                expect(selected).toHaveLength(3);
                expect(selected).toContain(1);
            }
        },
    );

    it(
        "values with no common factor, but no coprime pair, are an error in every variant",
        { tags: [...principle("DIAGNOSTICS-1.1"), "internal"] },
        async () => {
            // 6, 10 and 15 have no common factor, but each two of them have one
            const doenetML = `<selectFromSequence name="s" numToSelect="2" from="6" to="15" exclude="7 8 9 11 12 13 14" coprime/>`;
            for (const requestedVariantIndex of [1, 2, 3]) {
                const { errors, selected } = await load({
                    doenetML,
                    requestedVariantIndex,
                });
                expect(errors).eqls(["doenet-e0045"]);
                expect(selected).eq(null);
            }
        },
    );

    it(
        "coprime values that all share a factor are an error in every variant",
        { tags: [...principle("DIAGNOSTICS-1.1"), "internal"] },
        async () => {
            const doenetML = `<selectFromSequence name="s" numToSelect="2" from="2" to="4" exclude="3" coprime/>`;
            for (const requestedVariantIndex of [1, 2, 3]) {
                const { errors } = await load({
                    doenetML,
                    requestedVariantIndex,
                });
                expect(errors).eqls(["doenet-e0045"]);
            }
        },
    );

    it(
        "selectForVariants doesn't take a reference, so it can't make the count a value",
        { tags: principle("DIAGNOSTICS-1.1") },
        async () => {
            const doenetML = `<variantControl numVariants="2" variantNames="a b"/>
<select name="v">a b</select>
<p name="p"><select name="s"><option selectForVariants="$v">u</option><option selectForVariants="b">w</option></select></p>`;
            const results = new Set<string>();
            for (const requestedVariantIndex of [1, 2, 3, 4]) {
                const { core } = await createTestCore({
                    doenetML,
                    requestedVariantIndex,
                });
                const d = getDiagnosticsByType(core);
                results.add(
                    JSON.stringify([
                        d.errors.map((x) => x.code).sort(),
                        d.warnings.map((x) => x.code).sort(),
                    ]),
                );
            }
            // the same diagnostics in every variant
            expect(results.size).eq(1);
        },
    );
});

/**
 * What a selection is made from is fixed with it: a later change to
 * `numToSelect`, or to the range a selection draws from, is ignored, so a
 * select never chooses again, nor has to deal with a value that changed.
 */
describe("What a selection is made from is fixed with it @group4", async () => {
    // A numToSelect or a range can't change once the document loads: one
    // from an input is an error at load (D39, CHOICES-2.1). A value that changes
    // after a selection is made, a repeat's value in an iteration that was
    // removed and made again, is in `selectionParameters.test.ts`.
    it(
        "a numToSelect or a range from an input is an error at load",
        { tags: [...principle("CHOICES-2.1"), "internal"] },
        async () => {
            for (const doenetML of [
                `<mathInput name="mi" prefill="1"/><select name="s" numToSelect="$mi">a b c d</select>`,
                `<mathInput name="mi" prefill="1"/><selectFromSequence name="s" to="10" numToSelect="$mi"/>`,
                `<mathInput name="mi" prefill="1"/><selectPrimeNumbers name="s" to="50" numToSelect="$mi"/>`,
                `<mathInput name="mi" prefill="1"/><selectRandomNumbers name="s" numToSelect="$mi"/>`,
                `<mathInput name="mi" prefill="10"/><selectFromSequence name="s" to="$mi"/>`,
            ]) {
                const { errors } = await load({ doenetML });
                expect(errors, doenetML).eqls(["doenet-e0070"]);
            }
        },
    );

    it(
        "<selectRandomNumbers>: values replayed as given, even NaN",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<selectRandomNumbers name="s" type="binomial" numTrials="-1"/>`;
            const first = await load({ doenetML, requestedVariantIndex: 1 });
            const replayed = await load({
                doenetML,
                requestedVariant: first.generatedVariantInfo,
            });
            // it can't select as written, which is an error, replayed or not
            expect(first.errors).eqls(["doenet-w0129"]);
            expect(replayed.errors).eqls(["doenet-w0129"]);
            // taken as given: the variant, JSON round-tripped, holds `null`
            expect(replayed.selected).eqls([null]);
        },
    );
});

/**
 * A requested variant's choices are taken before anything a value decides
 * about a fresh selection: a select that is given choices doesn't draw, so a
 * count that changed, or a failure a value decides, doesn't touch them. An
 * empty list is a selection of nothing. A failure the DoenetML decides is
 * still an error, in every variant.
 */
describe("Requested choices come before a fresh selection @group4", async () => {
    const cases: {
        tag: string;
        before: string;
        after: string;
        variable: "selectedIndices" | "selectedValues";
    }[] = [
        {
            tag: "<select>, a count now 0",
            before: `<selectFromSequence name="n" from="2" to="2"/><select name="s" numToSelect="$n">a b c</select>`,
            after: `<selectFromSequence name="n" from="0" to="0"/><select name="s" numToSelect="$n">a b c</select>`,
            variable: "selectedIndices",
        },
        {
            tag: "<select>, nothing selected, a count now 1",
            before: `<selectFromSequence name="n" from="0" to="0"/><select name="s" numToSelect="$n">a b c</select>`,
            after: `<selectFromSequence name="n" from="1" to="1"/><select name="s" numToSelect="$n">a b c</select>`,
            variable: "selectedIndices",
        },
        {
            tag: "<selectFromSequence>, a count a value makes too many",
            before: `<selectFromSequence name="n" from="2" to="2"/><selectFromSequence name="s" to="3" numToSelect="$n"/>`,
            after: `<selectFromSequence name="n" from="4" to="4"/><selectFromSequence name="s" to="3" numToSelect="$n"/>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectFromSequence>, nothing selected, a count now 1",
            before: `<selectFromSequence name="n" from="0" to="0"/><selectFromSequence name="s" to="3" numToSelect="$n"/>`,
            after: `<selectFromSequence name="n" from="1" to="1"/><selectFromSequence name="s" to="3" numToSelect="$n"/>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectPrimeNumbers>, a count a value makes too many",
            before: `<selectFromSequence name="n" from="2" to="2"/><selectPrimeNumbers name="s" to="5" numToSelect="$n"/>`,
            after: `<selectFromSequence name="n" from="4" to="4"/><selectPrimeNumbers name="s" to="5" numToSelect="$n"/>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectRandomNumbers>, a count now 0",
            before: `<selectFromSequence name="n" from="2" to="2"/><selectRandomNumbers name="s" numToSelect="$n"/>`,
            after: `<selectFromSequence name="n" from="0" to="0"/><selectRandomNumbers name="s" numToSelect="$n"/>`,
            variable: "selectedValues",
        },
        {
            tag: "<selectRandomNumbers>, nothing selected, a count now 1",
            before: `<selectFromSequence name="n" from="0" to="0"/><selectRandomNumbers name="s" numToSelect="$n"/>`,
            after: `<selectFromSequence name="n" from="1" to="1"/><selectRandomNumbers name="s" numToSelect="$n"/>`,
            variable: "selectedValues",
        },
    ];

    for (const { tag, before, after, variable } of cases) {
        it(tag, { tags: ["internal"] }, async () => {
            for (const requestedVariantIndex of [1, 2, 3]) {
                const original = await load({
                    doenetML: before,
                    requestedVariantIndex,
                    variable,
                });
                const replayed = await load({
                    doenetML: after,
                    requestedVariant: original.generatedVariantInfo,
                    variable,
                });
                if (tag.includes("too many")) {
                    // a count no variant can select is an error at load,
                    // whatever choices are given (CHOICES-2.5)
                    expect(replayed.errors).eqls(["doenet-e0073"]);
                    continue;
                }
                expect(replayed.errors).eqls([]);
                expect(replayed.selected ?? []).eqls(original.selected ?? []);
                expect(replayed.numToSelect).eq(
                    (original.selected ?? []).length,
                );
            }
        });
    }

    it(
        "a failure the DoenetML decides is still an error with choices given",
        { tags: ["internal"] },
        async () => {
            const original = await load({
                doenetML: `<select name="s" numToSelect="2">a b c</select>`,
                variable: "selectedIndices",
            });
            const replayed = await load({
                doenetML: `<select name="s" numToSelect="4">a b c</select>`,
                requestedVariant: original.generatedVariantInfo,
                variable: "selectedIndices",
            });
            expect(replayed.errors).eqls(["doenet-e0035"]);
        },
    );

    it(
        "a coprime failure the DoenetML decides, found only from the values, is still an error with choices given",
        { tags: ["internal"] },
        async () => {
            // every value left, 2, 4 and 6, shares the factor 2, which the
            // select finds before it would draw (`selectionWithRequested`)
            const original = await load({
                doenetML: `<selectFromSequence name="s" from="2" to="6" exclude="5" numToSelect="2" coprime/>`,
            });
            expect(original.errors).eqls([]);
            const replayed = await load({
                doenetML: `<selectFromSequence name="s" from="2" to="6" exclude="3 5" numToSelect="2" coprime/>`,
                requestedVariant: original.generatedVariantInfo,
            });
            expect(replayed.errors).eqls(["doenet-e0045"]);
            expect(replayed.selected).eq(null);
        },
    );

    it(
        "a selection whose weights come from an input is an error at load",
        { tags: ["internal"] },
        async () => {
            // an option's weight can't come from an input (D39, CHOICES-2.1)
            const doenetML = `<mathInput name="w" prefill="1"/><select name="s"><option selectWeight="$w">a</option><option selectWeight="1-$w">b</option></select>`;
            const { errors } = await load({ doenetML });
            expect(errors).eqls(["doenet-e0070"]);
        },
    );

    it(
        "a copied option with no weight is taken when a variant gives it",
        { tags: ["internal"] },
        async () => {
            // a variant that picked the copied option while it had a weight
            const weighted = (weight: string) =>
                `<setup><option name="o" selectWeight="${weight}">q</option></setup><select name="s"><option>a</option><option copy="$o"/></select>`;
            let variantPickingIt;
            for (
                let requestedVariantIndex = 1;
                requestedVariantIndex <= 10;
                requestedVariantIndex++
            ) {
                const original = await load({
                    doenetML: weighted("1"),
                    requestedVariantIndex,
                    variable: "selectedIndices",
                });
                if (original.selected[0] === 2) {
                    variantPickingIt = original.generatedVariantInfo;
                    break;
                }
            }
            expect(variantPickingIt).toBeDefined();
            const { selected, errors } = await load({
                doenetML: weighted("0"),
                requestedVariant: variantPickingIt,
                variable: "selectedIndices",
            });
            expect(errors).eqls([]);
            expect(selected).eqls([2]);
        },
    );
});

/**
 * A reference decides a selection as what it names does (D39 CHOICES-2.1, DIAGNOSTICS-1.1,
 * DIAGNOSTICS-1.1): a reference to a component that cannot change, such as a
 * `<number>` written as a literal, is decided by the DoenetML, so a
 * selection it makes impossible is an error when the document loads, in
 * every variant. One to an input is an error at load (CHOICES-2.1), and one to
 * another random choice that can make it impossible is too, naming the
 * value (CHOICES-2.5).
 */
describe("A reference to what cannot change decides a selection @group4", async () => {
    const cases: {
        tag: string;
        select: (n: string) => string;
        variable: "selectedIndices" | "selectedValues";
        code: string;
    }[] = [
        {
            tag: "<select> numToSelect",
            select: (n) => `<select name="s" numToSelect="${n}">u v w</select>`,
            variable: "selectedIndices",
            code: "doenet-e0035",
        },
        {
            tag: "<selectFromSequence> numToSelect",
            select: (n) =>
                `<selectFromSequence name="s" to="2" numToSelect="${n}"/>`,
            variable: "selectedValues",
            code: "doenet-e0036",
        },
        {
            tag: "<selectPrimeNumbers> to",
            select: (n) =>
                `<selectPrimeNumbers name="s" to="${n}" numToSelect="5"/>`,
            variable: "selectedValues",
            code: "doenet-e0047",
        },
    ];

    for (const { tag, select, variable, code } of cases) {
        it(
            `${tag} from a reference to a literal is an error at load, in every variant`,
            {
                tags: [
                    ...principle("CHOICES-2.1", "DIAGNOSTICS-1.1"),
                    "internal",
                ],
            },
            async () => {
                for (const requestedVariantIndex of [1, 2, 3]) {
                    const { errors, infos } = await load({
                        doenetML: `<number name="n">4</number>${select("$n")}`,
                        requestedVariantIndex,
                        variable,
                    });
                    expect(errors).eqls([code]);
                    expect(infos).not.toContain(code);
                }
            },
        );

        it(
            `${tag} through a chain of references to literals is an error`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors } = await load({
                    doenetML: `<number name="m">4</number><number name="n">$m</number>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls([code]);
            },
        );

        it(
            `${tag} from an input is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<mathInput name="n" prefill="4"/>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0070"]);
                expect(infos).not.toContain(code);
            },
        );

        it(
            `${tag} from a literal an input is bound to is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<number name="n">4</number><mathInput bindValueTo="$n"/>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0070"]);
                expect(infos).not.toContain(code);
            },
        );

        it(
            `${tag} from a literal in an iteration of a repeat is an error`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors } = await load({
                    doenetML: `<repeat name="r" for="1" valueName="v"><number name="n">4</number></repeat>${select("$r[1].n")}`,
                    variable,
                });
                expect(errors).eqls([code]);
            },
        );

        it(
            `${tag} from a literal an input in an iteration of a repeat is bound to is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<repeat name="r" for="1" valueName="v"><number name="n">4</number><mathInput bindValueTo="$n"/></repeat>${select("$r[1].n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0070"]);
                expect(infos).not.toContain(code);
            },
        );

        it(
            `${tag} from a literal a spreadsheet's cell references is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<number name="n">4</number><spreadsheet><cell>$n</cell></spreadsheet>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0070"]);
                expect(infos).not.toContain(code);
            },
        );

        it(
            `${tag} from a literal an input holds as its child is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                for (const input of [
                    `<mathInput>$n</mathInput>`,
                    `<mathInput><math>$n</math></mathInput>`,
                ]) {
                    const { errors, infos } = await load({
                        doenetML: `<number name="n">4</number>${input}${select("$n")}`,
                        variable,
                    });
                    expect(errors).eqls(["doenet-e0070"]);
                    expect(infos).not.toContain(code);
                }
            },
        );

        it(
            `${tag} from a literal a fixed input holds as its child is an error`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors } = await load({
                    doenetML: `<number name="n">4</number><mathInput fixed>$n</mathInput>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls([code]);
            },
        );

        it(
            `${tag} from a literal a fixed cell of a spreadsheet references is an error`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                for (const spreadsheet of [
                    `<spreadsheet><cell fixed>$n</cell></spreadsheet>`,
                    `<spreadsheet><row fixed><cell>Count</cell><cell>$n</cell></row></spreadsheet>`,
                ]) {
                    const { errors } = await load({
                        doenetML: `<number name="n">4</number>${spreadsheet}${select("$n")}`,
                        variable,
                    });
                    expect(errors).eqls([code]);
                }
            },
        );

        it(
            `${tag} from a literal in a fixed point in a group in a graph is an error`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors } = await load({
                    doenetML: `<number name="n">4</number><graph><group><point fixed>($n,1)</point></group></graph>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls([code]);
            },
        );

        it(
            `${tag} from a literal in a point in a group a reader drags is an error at load, a reader can change it (CHOICES-2.1)`,
            { tags: [...principle("CHOICES-2.1"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<number name="n">4</number><graph><group><point>($n,1)</point></group></graph>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0070"]);
                expect(infos).not.toContain(code);
            },
        );

        it(
            `${tag} from another random choice is an error at load (CHOICES-2.5)`,
            { tags: [...principle("CHOICES-2.5"), "internal"] },
            async () => {
                const { errors, infos } = await load({
                    doenetML: `<selectFromSequence name="n" from="4" to="5"/>${select("$n")}`,
                    variable,
                });
                expect(errors).eqls(["doenet-e0073"]);
                expect(infos).not.toContain(code);
            },
        );
    }
});
