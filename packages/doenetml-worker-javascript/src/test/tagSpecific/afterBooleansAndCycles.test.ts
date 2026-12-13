import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { updateBooleanInputValue } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { setLoadCycleBackstop } from "../../utils/loadCycleBlame";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Leftovers of the boolean and cycle work (Doenet/DoenetML#2669).
 */

/** The text of each of `names`, and each diagnostic but accessibility. */
async function shown(
    doenetML: string,
    names: string[],
    requestedVariantIndex = 1,
) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
        requestedVariantIndex,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const texts: string[] = [];
    for (const name of names) {
        texts.push(
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.text,
        );
    }
    return {
        core,
        resolvePathToNodeIdx,
        texts,
        diagnostics: (core.core!.diagnostics as any[])
            .filter((d) => d.type !== "accessibility")
            .map((d) => `${d.type} ${d.code}`),
    };
}
describe("A reference resolved again when what it names is made anew @group4", async () => {
    it(
        "takes its trigger away with it (REPEATS-1.2)",
        { tags: [...principle("REPEATS-1.2"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<booleanInput name="bi"/>
<conditionalContent name="cc"><case condition="$bi"><math name="x">(1,2,3)</math></case><else><math name="x">(4,5)</math></else></conditionalContent>
<repeat name="r" for="1" valueName="v">$cc.x</repeat>
<math name="e2" extend="$r[1]"/>
<p name="p">$e2 $e2[2]</p>`,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            const triggers = (core.core as any).dependencies.updateTriggers
                .dependenciesMissingComponentBySpecifiedName as Record<
                string,
                any[]
            >;
            const e2 = await resolvePathToNodeIdx("e2");
            const waiting = [...(triggers[e2] ?? [])];
            // `$e2` and `$e2[2]` wait for `e2` to be made anew
            expect(waiting.length).greaterThan(0);

            // A dependency that is deleted takes away the triggers it set,
            // so a reader deleted while `e2` stays is not resolved again
            // when `e2` is made anew.
            for (const dependency of waiting) {
                dependency.deleteFromUpdateTriggers();
            }
            expect(triggers[e2] ?? []).eqls([]);
        },
    );
});

/**
 * An index after a `<select>` some of whose options hold nothing and others
 * something names nothing only in the variants picking an empty one: which
 * is picked is random, so it is an info, as after a `<conditionalContent>`
 * whose `<else>` is empty. When every option holds nothing, the DoenetML
 * decides it: a warning in every variant.
 */
describe("An index after a pick that may hold nothing @group4", async () => {
    it(
        "is an info in the variants picking an empty option (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-1.1") },
        async () => {
            for (const option of [`<group/>`, ``]) {
                const doenetML = `<select name="s"><option>${option}</option><option><math>(1,2)</math></option></select>
<p name="p">$s[1][1]</p><p name="p1">$s[1]</p>`;
                const seen = new Set<string>();
                for (const variant of [1, 2, 3, 4]) {
                    const { texts, diagnostics } = await shown(
                        doenetML,
                        ["p1"],
                        variant,
                    );
                    seen.add(texts[0]);
                    if (texts[0] === "＿") {
                        expect(diagnostics).eqls([
                            "info doenet-w0188",
                            "info doenet-w0188",
                        ]);
                    } else {
                        expect(texts).eqls(["1"]);
                        expect(diagnostics).eqls(["info doenet-w0100"]);
                    }
                }
                expect([...seen].sort()).eqls(["1", "＿"]);
            }
        },
    );

    it(
        "is an info through a select nested in an option (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-1.1") },
        async () => {
            const doenetML = `<select name="s"><option><select><option><group/></option><option><math>(1,2)</math></option></select></option><option><math>(3,4)</math></option></select>
<p name="p">$s[1][1]</p><p name="p1">$s[1]</p>`;
            const seen = new Set<string>();
            for (const variant of [1, 2, 3, 4, 5, 6]) {
                const { texts, diagnostics } = await shown(
                    doenetML,
                    ["p1"],
                    variant,
                );
                seen.add(texts[0]);
                if (texts[0] === "＿") {
                    expect(diagnostics).eqls([
                        "info doenet-w0188",
                        "info doenet-w0188",
                    ]);
                } else {
                    expect(diagnostics).eqls(["info doenet-w0100"]);
                }
            }
            expect([...seen].sort()).eqls(["1", "3", "＿"]);
        },
    );

    it(
        "is a warning when every option holds nothing (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            for (const doenetML of [
                `<select name="s"><option><group/></option><option><group/></option></select>
<p name="p">$s[1][1]</p>`,
                // also through a nested select
                `<select name="s"><option><select><option><group/></option><option/></select></option><option><group/></option></select>
<p name="p">$s[1][1]</p>`,
            ]) {
                for (const variant of [1, 2, 3]) {
                    const { texts, diagnostics } = await shown(
                        doenetML,
                        ["p"],
                        variant,
                    );
                    expect(texts).eqls(["＿"]);
                    expect(diagnostics).eqls(["warning doenet-w0188"]);
                }
            }
        },
    );
});

/**
 * An index into a pick of a `<group>` made from a reference (`$g`,
 * `<group extend="$g"/>`, `<group copy="$g"/>`) holding several is an error
 * at load (`doenet-e0095`, CHOICES-1.5). A name given inside `g` is the copy's own
 * (NAMES-1.4), so `$s.P` would not find it: the advice is to name the group in
 * each option and write both names, `$s.h.P`, which works.
 */
describe("An index into a pick of a group made from a reference @group4", async () => {
    const setup = `<setup><group name="g"><math name="P">1</math><math>2</math></group></setup>`;
    it(
        "advises naming the group in each option (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            for (const written of [
                `$g`,
                `<group extend="$g"/>`,
                `<group copy="$g"/>`,
            ]) {
                const { core } = await shown(
                    `${setup}<select name="s"><option>${written}</option><option><math>4</math></option></select>
<p name="p">$s[1][2]</p>`,
                    ["p"],
                );
                const [error] = getDiagnosticsByType(core).errors;
                expect(error.code).eq("doenet-e0095");
                expect(error.message).eq(
                    '`$s[1][2]` can\'t be used: an index after `s` reaches into what the pick holds, which must be one component of one type in every option, and option 1 holds several. To use a component inside, write the group as `<group name="h" extend="$g"/>` in each, and refer to the component by both names, such as `$s.h.P`: a name inside `$g` is the copy\'s own, and isn\'t found from `s` alone.',
                );
            }
            // what it advises works
            for (const variant of [1, 2]) {
                const { texts, diagnostics } = await shown(
                    `${setup}<select name="s"><option><group name="h" extend="$g"/></option><option><group name="h"><math name="P">3</math><math>4</math></group></option></select>
<p name="p">$s.h.P</p>`,
                    ["p"],
                    variant,
                );
                expect(["1", "3"]).toContain(texts[0]);
                expect(diagnostics).eqls([]);
            }
        },
    );

    it(
        "advises naming the group for a property after the pick, too (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            const points = `<setup><group name="g"><point name="P">(1,2)</point><point>(3,4)</point></group></setup>`;
            for (const written of [`$g`, `<group extend="$g"/>`]) {
                const { core } = await shown(
                    `${points}<select name="s"><option>${written}</option><option><point>(5,6)</point></option></select>
<p name="p">$s.x</p>`,
                    ["p"],
                );
                const [warning] = getDiagnosticsByType(core).warnings;
                expect(warning.code).eq("doenet-w0191");
                expect(warning.message).eq(
                    '`$s.x`: a property after a pick of `s` passes into it only when it holds one component, and option 1 holds several. A name inside `$g` is the copy\'s own, so write the group as `<group name="h" extend="$g"/>` in each, give the component you mean a name, such as `name="P"`, and write `$s.h.P.x`.',
                );
            }
            // what it advises works
            for (const variant of [1, 2]) {
                const { texts, diagnostics } = await shown(
                    `${points}<select name="s"><option><group name="h" extend="$g"/></option><option><group name="h"><point name="P">(5,6)</point></group></option></select>
<p name="p">$s.h.P.x</p>`,
                    ["p"],
                    variant,
                );
                expect(["1", "5"]).toContain(texts[0]);
                expect(diagnostics).eqls([]);
            }
        },
    );

    it(
        "keeps the advice to name a component written in place (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            const { core } = await shown(
                `<select name="s"><option><group><math>1</math><math>2</math></group></option><option><math>4</math></option></select>
<p name="p">$s[1][2]</p>`,
                ["p"],
            );
            const [error] = getDiagnosticsByType(core).errors;
            expect(error.message).toMatch(
                /To use a component inside, give it a name in each and refer to it by that name\.$/,
            );
        },
    );
});

/**
 * `<number>` whose child is a `<boolean>`: a boolean is not a number
 * (D47 decision 3), so the number has no value from it, which is missing
 * and shows as `＿` (VALUES-2.3), as one from a reference to nothing does, in
 * whatever reads it.
 */
describe("A number made from a boolean @group4", async () => {
    it(
        "shows a blank, not NaN (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, texts } = await shown(
                `<number name="n1"><boolean>true</boolean></number>
<p name="p">$n1</p><p name="p2">$n1.text</p><text name="t">$n1</text><math name="m">$n1</math>`,
                ["p", "p2", "t", "m"],
            );
            expect(texts).eqls(["＿", "＿", "＿", "＿"]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                    .valueMissing,
            ).eq(true);
        },
    );
});

/**
 * `elementof` and `notelementof` (and `∈`, `∉`) are relations, so a
 * `<number convertBoolean>` counts what they give as 1 or 0, as it does a
 * comparison (D67 decision 1). `in` is not one: it is `i` times `n`.
 */
describe("Membership counted as a number @group4", async () => {
    it(
        "counts elementof and notelementof as 1 or 0 (VALUES-1.1)",
        { tags: principle("VALUES-1.1") },
        async () => {
            const { texts } = await shown(
                `<boolean name="b">true</boolean><number name="k">3</number>
<number name="n1" convertBoolean>$b elementof {1,2}</number>
<number name="n2" convertBoolean>$b notelementof {1,2}</number>
<number name="n3" convertBoolean>($k elementof {1,2}) + 1</number>
<number name="n4" convertBoolean>($k ∉ {1,2}) + 1</number>`,
                ["n1", "n2", "n3", "n4"],
            );
            expect(texts).eqls(["1", "0", "1", "2"]);
        },
    );
});

/**
 * A warning about a number or a math where true or false is wanted names
 * what the author wrote (DIAGNOSTICS-2.3): a math is called a math, and an operator
 * is spelled as the author spelled it (`!=`, `not`, `<=`), not as the
 * symbol math-expressions writes for it (`≠`, `¬`, `≤`), unless the author
 * wrote the symbol.
 */
describe("A warning about a boolean and a number names what is written @group4", async () => {
    const values = `<math name="m">x</math><number name="n">2</number><boolean name="b0">true</boolean>`;
    async function messages(doenetML: string) {
        const { core } = await shown(`${values}${doenetML}`, []);
        return getDiagnosticsByType(core).warnings.map(
            (warning) => warning.message,
        );
    }

    it(
        "calls a math a math (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            expect(await messages(`<boolean>$m</boolean>`)).eqls([
                "`$m` is a math, not true or false, so it is a blank here. To test it, write a comparison such as `$m != 0`.",
            ]);
            expect(await messages(`<boolean>$m + 1 = true</boolean>`)).eqls([
                "`$m + 1` is a math, not true or false, so comparing it with `true` is a blank. To test it, write a comparison such as `$m + 1 != 0`.",
            ]);
            expect(await messages(`<booleanInput bindValueTo="$m"/>`)).eqls([
                "A `<booleanInput>` can't edit `$m`, which is a math, not true or false, so it is bound to a blank. To edit it, write `<mathInput>$m</mathInput>`.",
            ]);
            // and a number a number
            expect(await messages(`<boolean>$n + 1</boolean>`)).eqls([
                "`$n + 1` is a number, not true or false, so it is a blank here. To test it, write a comparison such as `$n + 1 != 0`.",
            ]);
        },
    );

    it(
        "spells an operator as written (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            for (const [written, quoted] of [
                [`not $b0`, `(not $b0)`],
                [`$n != 1`, `($n != 1)`],
                [`$n <= 1`, `($n <= 1)`],
                [`$n >= 1`, `($n >= 1)`],
                [`$n ≠ 1`, `($n ≠ 1)`],
            ]) {
                expect(
                    await messages(
                        `<number convertBoolean>(${written}) = 1</number>`,
                    ),
                ).eqls([
                    `Here \`${quoted}\` counts as 1 when true and 0 when false, so comparing it with a number works, but is hard to read. To test it, write \`${quoted}\` or \`${quoted} = true\`.`,
                ]);
            }
        },
    );
});

/**
 * The errors of `doenetML`, as `code line:column-endColumn` (on line 1),
 * and the text of a `<p name="rest">` after it.
 */
async function errorsAndRest(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML: `${doenetML}<p name="rest">rest</p>`,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    return {
        core,
        resolvePathToNodeIdx,
        errors: errorsOf(core),
        rest: stateVariables[await resolvePathToNodeIdx("rest")].stateValues
            .text,
    };
}

function errorsOf(core: any) {
    return getDiagnosticsByType(core).errors.map(
        (error) =>
            `${error.code} ${error.position?.start.line}:${error.position?.start.column}-${error.position?.end.column}`,
    );
}

/** `doenet-e0005` at each of `written` in `doenetML`, as `errorsOf` gives it. */
function cyclesAt(doenetML: string, written: string[]) {
    return written.map((text) => {
        const start = doenetML.indexOf(text) + 1;
        return `doenet-e0005 1:${start}-${start + text.length}`;
    });
}

/**
 * `errorsAndRest` of a document with a cycle at each of `written`, which
 * only the load check stops: with the backstop off, and failing at load if
 * the check misses one, as the document would then run away (hang or
 * overflow its stack) when it runs, rather than fail.
 */
async function cyclesAtLoadAndRest(doenetML: string, written: string[]) {
    const expected = cyclesAt(doenetML, written);
    const cycles = await import("../../utils/dast/referenceCycles");
    const check = cycles.breakReferenceCycles;
    const spy = vi
        .spyOn(cycles, "breakReferenceCycles")
        .mockImplementation((args) => {
            const found = check(args);
            const atLoad = found
                .filter((diagnostic) => diagnostic.code === "doenet-e0005")
                .map(
                    (diagnostic) =>
                        `doenet-e0005 ${diagnostic.position?.start.line}:${diagnostic.position?.start.column}-${diagnostic.position?.end.column}`,
                );
            const missed = expected.filter((cycle) => !atLoad.includes(cycle));
            if (missed.length > 0) {
                throw Error(
                    `The load check missed ${missed.join(", ")}, so the document would run away.`,
                );
            }
            return found;
        });
    const backstopWas = setLoadCycleBackstop(false);
    try {
        return await errorsAndRest(doenetML);
    } finally {
        setLoadCycleBackstop(backstopWas);
        spy.mockRestore();
    }
}

/**
 * A container whose content is its children (a `<p>`, a `<graph>`, a
 * `<caption>`) holds what a reference to it copies, so `$q` in the label
 * of a point that `q` holds, itself or through an extend in a `<group>` or
 * a `<conditionalContent>`, is a copy of `q` inside `q`: a cycle. It is
 * found when the document loads, from the DoenetML alone, an error at
 * each reference on it, also in a case not shown, and the rest renders
 * (NAMES-1.7, DIAGNOSTICS-1.1). `$q.text`, a value, holds no copy, and is no cycle.
 */
describe("A container referenced in the label of a point it holds @group2", async () => {
    const pointInP = `<p name="q"><point name="a">(1,2)<label>$q</label></point></p>`;
    for (const doenetML of [
        pointInP,
        `<graph name="q"><point name="a">(1,2)<label>$q</label></point></graph>`,
        `<figure><caption name="q"><point name="a">(1,2)<label>$q</label></point></caption></figure>`,
    ]) {
        it(
            `is a cycle at load: ${doenetML} (NAMES-1.7)`,
            { tags: principle("NAMES-1.7", "DIAGNOSTICS-1.1") },
            async () => {
                const { errors, rest } = await errorsAndRest(doenetML);
                expect(errors).eqls(cyclesAt(doenetML, ["$q"]));
                expect(rest).eq("rest");
            },
        );
    }

    const extendInGroup = `<p name="q"><group><point name="b" extend="$a"/></group></p><graph><point name="a">(1,2)<label>$q</label></point></graph>`;
    it(
        "is a cycle at load through a group holding an extend of the point (NAMES-1.7)",
        { tags: principle("NAMES-1.7", "DIAGNOSTICS-1.1") },
        async () => {
            const { errors, rest } = await errorsAndRest(extendInGroup);
            expect(errors).eqls(
                cyclesAt(extendInGroup, [
                    `<point name="b" extend="$a"/>`,
                    "$q",
                ]),
            );
            expect(rest).eq("rest");
        },
    );

    for (const inCase of [
        `<p name="q"><point name="a">(1,2)<label>$q</label></point></p>`,
        `<p name="q"><group><point name="b" extend="$a"/></group></p>`,
    ]) {
        it(
            `is a cycle at load in a case not shown: ${inCase} (DIAGNOSTICS-1.1)`,
            { tags: principle("NAMES-1.7", "DIAGNOSTICS-1.1") },
            async () => {
                const graph = inCase.includes("$a")
                    ? `<graph><point name="a">(1,2)<label>$q</label></point></graph>`
                    : "";
                const doenetML = `<booleanInput name="bi"/><conditionalContent><case condition="$bi">${inCase}</case></conditionalContent>${graph}`;
                const { core, resolvePathToNodeIdx, errors, rest } =
                    await errorsAndRest(doenetML);
                const expected = cyclesAt(
                    doenetML,
                    inCase.includes("$a")
                        ? [`<point name="b" extend="$a"/>`, "$q"]
                        : ["$q"],
                );
                expect(errors).eqls(expected);
                expect(rest).eq("rest");

                // shown, it reports nothing more
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx("bi"),
                    core,
                });
                await core.returnAllStateVariables(false, true);
                expect(errorsOf(core)).eqls(expected);
            },
        );
    }

    it(
        "is a cycle with the reference in a text in the label, but not through .text (NAMES-1.7)",
        { tags: principle("NAMES-1.7") },
        async () => {
            const inText = `<p name="q">B: <point name="b" extend="$a"/></p><graph><point name="a">(1,2)<label><text>$q</text></label></point></graph>`;
            const { errors } = await errorsAndRest(inText);
            expect(errors).eqls(
                cyclesAt(inText, [`<point name="b" extend="$a"/>`, "$q"]),
            );

            const { errors: viaText, rest } = await errorsAndRest(
                `<p name="q"><point name="a">(1,2)<label>$q.text</label></point></p>`,
            );
            expect(viaText).eqls([]);
            expect(rest).eq("rest");
        },
    );
});

/**
 * What reads the value of a copy of a container reads no label in it: a
 * `<text>`, a `<boolean>` or a `<math>` given `$q` of a `<p name="q">` drops
 * the `<p>` (`doenet-w0107`), and an `<em>`'s text is that of what it
 * holds, labels aside. So `$t` of such a tag, in the label of a point `q`
 * holds, is no cycle, though the copy of `q` holds that label. A copy
 * written in that label, also in a `<text>`, is one (NAMES-1.7, DIAGNOSTICS-2.5).
 */
describe("A copy of a container read as a value in the label of a point it holds @group2", async () => {
    const pointInP = `<p name="q">Q<point name="a">(1,2)<label>$t</label></point></p>`;
    for (const reader of [
        `<text name="t">$q</text>`,
        `<boolean name="t">$q = 1</boolean>`,
        `<math name="t">$q</math>`,
    ]) {
        it(
            `is no cycle: ${reader} (NAMES-1.7, DIAGNOSTICS-2.5)`,
            { tags: principle("NAMES-1.7", "DIAGNOSTICS-2.5") },
            async () => {
                const { core, errors, rest } = await errorsAndRest(
                    `${pointInP}${reader}`,
                );
                expect(errors).eqls([]);
                expect(
                    getDiagnosticsByType(core).warnings.map(
                        (warning) => warning.code,
                    ),
                ).eqls(["doenet-w0107"]);
                expect(rest).eq("rest");
            },
        );
    }

    it(
        "is no cycle through an <em>, whose text it reads (NAMES-1.7, DIAGNOSTICS-2.5)",
        { tags: principle("NAMES-1.7", "DIAGNOSTICS-2.5") },
        async () => {
            const { core, resolvePathToNodeIdx, errors } = await errorsAndRest(
                `<em name="q">Q<point name="a">(1,2)<label>$t</label></point></em><text name="t">$q</text>`,
            );
            expect(errors).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("t")].stateValues
                    .text,
            ).eq("Q(1, 2)");
        },
    );

    for (const inLabel of [`<text>$q</text>`, `<math>$q</math>`]) {
        const doenetML = `<p name="q">Q<point name="a">(1,2)<label>${inLabel}</label></point></p>`;
        it(
            `is a cycle with ${inLabel} in that label (NAMES-1.7)`,
            { tags: principle("NAMES-1.7") },
            async () => {
                const { errors, rest } = await errorsAndRest(doenetML);
                expect(errors).eqls(cyclesAt(doenetML, ["$q"]));
                expect(rest).eq("rest");
            },
        );
    }
});

/**
 * A copy makes, as it is made, a copy of each reference or tag written in
 * what it copies, through a `<group>`, a `copy` of any tag (which pastes
 * what is written in it), a tag that is itself a reference, and a name the
 * options of a `<select>` declare. A copy of a container in the label of a
 * point it holds, made so, holds itself: it ran away when the document
 * ran, so it is found at load (NAMES-1.7, DIAGNOSTICS-1.1). A reference to a group in
 * the label of a point that group holds reads the point's value, and is
 * no cycle (review).
 */
describe("A copy of a container made by what a copy copies, in the label of a point it holds @group2", async () => {
    const pointInP = (inLabel: string) =>
        `<p name="q">Q<point name="a">(1,2)<label>${inLabel}</label></point></p>`;
    for (const [how, doenetML, references] of [
        [
            "a reference to a group holding $q",
            `${pointInP("$g")}<group name="g">$q</group>`,
            ["$g", "$q"],
        ],
        [
            "an extend of a group holding $q",
            `${pointInP(`<group extend="$g"/>`)}<group name="g">$q</group>`,
            [`<group extend="$g"/>`, "$q"],
        ],
        [
            "a copy of a text holding $q",
            `${pointInP(`<text copy="$t"/>`)}<text name="t">$q</text>`,
            [`<text copy="$t"/>`, "$q"],
        ],
        [
            "a copy of a math holding $q",
            `${pointInP(`<math copy="$m"/>`)}<math name="m">$q</math>`,
            [`<math copy="$m"/>`, "$q"],
        ],
        [
            "a reference to a paragraph extending one holding $q",
            `${pointInP("$w2")}<p name="w">$q</p><p name="w2" extend="$w"/>`,
            ["$w2", "$q", `<p name="w2" extend="$w"/>`],
        ],
        [
            "a name an option declares",
            `<select><option><p name="q">Q<point name="a">(1,2)<label>$w</label></point></p></option></select><p name="w">$q</p>`,
            ["$w", "$q"],
        ],
    ] as [string, string, string[]][]) {
        it(
            `is a cycle at load through ${how} (NAMES-1.7, DIAGNOSTICS-1.1)`,
            {
                tags: [
                    ...principle("NAMES-1.7", "DIAGNOSTICS-1.1"),
                    "internal",
                ],
            },
            async () => {
                // found by the load check: the copies run away when the
                // document runs
                const { errors, rest } = await cyclesAtLoadAndRest(
                    doenetML,
                    references,
                );
                expect(errors).eqls(cyclesAt(doenetML, references));
                expect(rest).eq("rest");
            },
        );
    }

    it(
        "is no cycle: a group referenced in the label of a point it holds (NAMES-1.7)",
        { tags: principle("NAMES-1.7") },
        async () => {
            const { errors, rest } = await errorsAndRest(
                `<p name="q">Q<group name="g"><point name="a">(1,2)<label>$g</label></point></group></p>`,
            );
            expect(errors).eqls([]);
            expect(rest).eq("rest");
        },
    );
});

/**
 * What reads the value of a tag reads no label of what it holds, and a
 * `<text>` or a `<math>` given `$q` of a `<p name="q">` drops the `<p>`
 * (`doenet-w0107`), reading nothing of it. So `$t` of `<text
 * name="t">$q</text>` is no cycle in the label of the point an extend in
 * `q` is of, in a `<text>` written in `q`, or in the label of a point a
 * reference in `<em name="q">` is of; nor is `$q.text` in that label. The
 * copies are still found: `$q` in that label is a cycle, and so is `$t` in
 * a `<text>` in an `<em name="q">`, whose text `t` reads (NAMES-1.7, DIAGNOSTICS-2.5).
 */
describe("A value read of a tag holding a copy of a point @group2", async () => {
    const graph = (inLabel: string) =>
        `<graph><point name="a">(1,2)<label>${inLabel}</label></point></graph>`;
    for (const [what, doenetML, texts] of [
        [
            "an extend in a paragraph",
            `<p name="q">Q<point name="b" extend="$a"/></p>${graph("$t")}<text name="t">$q</text>`,
            { t: "" },
        ],
        [
            "an extend in an em",
            `<em name="q">Q<point name="b" extend="$a"/></em>${graph("$t")}<text name="t">$q</text>`,
            { t: "Q(1, 2)" },
        ],
        [
            "a copy in an em",
            `<em name="q">Q<point name="b" copy="$a"/></em>${graph("$t")}<text name="t">$q</text>`,
            { t: "Q(1, 2)" },
        ],
        [
            "a reference in an em",
            `<em name="q">Q $a</em>${graph("$t")}<text name="t">$q</text>`,
            { t: "Q (1, 2)" },
        ],
        [
            "its text, with an extend in a paragraph",
            `<p name="q">Q<point name="b" extend="$a"/></p>${graph("$q.text")}`,
            { q: "Q(1, 2)" },
        ],
        [
            "a text in a paragraph",
            `<p name="q"><text name="u">$t</text></p><text name="t">$q</text>`,
            { t: "", u: "" },
        ],
        [
            "a math in a paragraph",
            `<p name="q"><math name="u">$t</math></p><text name="t">$q</text>`,
            { t: "" },
        ],
    ] as [string, string, Record<string, string>][]) {
        it(
            `is no cycle: ${what} (NAMES-1.7, DIAGNOSTICS-2.5)`,
            { tags: principle("NAMES-1.7", "DIAGNOSTICS-2.5") },
            async () => {
                const { core, resolvePathToNodeIdx, errors, rest } =
                    await errorsAndRest(doenetML);
                expect(errors).eqls([]);
                expect(rest).eq("rest");
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [name, text] of Object.entries(texts)) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.text,
                    ).eq(text);
                }
            },
        );
    }

    for (const [what, doenetML, references] of [
        [
            "$q in the label of the point an extend in q is of",
            `<p name="q">Q<point name="b" extend="$a"/></p>${graph("$q")}`,
            [`<point name="b" extend="$a"/>`, "$q"],
        ],
        [
            "a text in an em that the text it reads reads",
            `<em name="q"><text name="u">$t</text></em><text name="t">$q</text>`,
            ["$t", "$q"],
        ],
    ] as [string, string, string[]][]) {
        it(
            `is a cycle: ${what} (NAMES-1.7, DIAGNOSTICS-1.1)`,
            { tags: principle("NAMES-1.7", "DIAGNOSTICS-1.1") },
            async () => {
                const { errors, rest } = await errorsAndRest(doenetML);
                expect(errors).eqls(cyclesAt(doenetML, references));
                expect(rest).eq("rest");
            },
        );
    }
});

/**
 * Children written on a `<group extend="$g2">` are the extend's own (D71
 * decision 3). In an option of a `<select>` or the template of a
 * `<repeat>`, they were copied from components that are never made, and
 * waited for them: a circular dependency where there is none. They shadow
 * nothing, and the group holds `g2`'s content and then its own.
 */
describe("Children written on an extend in an option or a template @group2", async () => {
    const g2 = `<group name="g2"><math>1</math></group>`;
    for (const [where, doenetML] of [
        [
            "an option",
            `${g2}<select name="s"><option><group extend="$g2"><math>5</math></group></option></select><p name="p">$s</p>`,
        ],
        [
            "a repeat's template",
            `${g2}<repeat name="s" for="1"><group extend="$g2"><math>5</math></group></repeat><p name="p">$s</p>`,
        ],
        [
            "an option, nested",
            `${g2}<select name="s"><option><group><group extend="$g2"><number>5</number></group></group></option></select><p name="p">$s</p>`,
        ],
    ]) {
        it(
            `are no cycle in ${where} (NAMES-1.7)`,
            { tags: principle("NAMES-1.7") },
            async () => {
                const { texts, diagnostics } = await shown(doenetML, ["p"]);
                expect(diagnostics).eqls([]);
                expect(texts).eqls(["15"]);
            },
        );
    }
});

/**
 * A `<collect>` copies what it collects as it is made, and an index into
 * what a `<repeat>` or a `<collect>` makes copies an item made from what is
 * written in it. A copy of a container so made in the label of a point it
 * holds holds itself: the run time overflowed its stack, threw, or ran
 * away, so it is found at load (NAMES-1.7, DIAGNOSTICS-1.1). A `<collect>` made a list
 * of points reads no label of a point it collects, but an extend of a point
 * collected there is made with that label (review 4).
 */
describe("A copy of a container made by a collect or an index, in the label of a point it holds @group2", async () => {
    const pointInP = (inLabel: string) =>
        `<p name="q">Q<point name="a">(1,2)<label>${inLabel}</label></point></p>`;
    const graph = (inLabel: string) =>
        `<graph><point name="a">(1,2)<label>${inLabel}</label></point></graph>`;
    for (const [how, doenetML, references] of [
        [
            "a collect of paragraphs holding $q",
            `${pointInP("$c")}<collect name="c" from="$w" componentType="p"/><section name="w"><p>$q</p></section>`,
            ["$c", `<collect name="c" from="$w" componentType="p"/>`, "$q"],
        ],
        [
            "two collects, each of a paragraph holding the other",
            `<section name="w1"><p>A<collect from="$w2" componentType="p"/></p></section><section name="w2"><p>B<collect from="$w1" componentType="p"/></p></section>`,
            [
                `<collect from="$w2" componentType="p"/>`,
                `<collect from="$w1" componentType="p"/>`,
            ],
        ],
        [
            "a list of points collected, holding an extend of the point",
            `${graph("$c")}<collect name="c" from="$w" componentType="point"/><graph name="w"><point name="b" extend="$a"/></graph>`,
            [
                "$c",
                `<collect name="c" from="$w" componentType="point"/>`,
                `<point name="b" extend="$a"/>`,
            ],
        ],
        [
            "an index into a repeat holding $q",
            `${pointInP("$r[1]")}<repeat name="r" for="1 2"><p>$q</p></repeat>`,
            ["$r[1]", "$q"],
        ],
        [
            "a name after an index into a repeat",
            `${pointInP("$r[1].w")}<repeat name="r" for="1 2"><p name="w">$q</p></repeat>`,
            ["$r[1].w", "$q"],
        ],
        [
            "an index into a collect",
            `${pointInP("$c[1]")}<collect name="c" from="$w" componentType="p"/><section name="w"><p>$q</p></section>`,
            ["$c[1]", `<collect name="c" from="$w" componentType="p"/>`, "$q"],
        ],
        [
            "a collect from an extend of a section",
            `${pointInP("$c")}<section name="w"><p>$q</p></section><section name="r" extend="$w"/><collect name="c" from="$r" componentType="p"/>`,
            ["$c", "$q", `<collect name="c" from="$r" componentType="p"/>`],
        ],
        [
            "a collect from a section holding a reference to a group",
            `${pointInP("$c")}<group name="g"><p>$q</p></group><section name="w">$g</section><collect name="c" from="$w" componentType="p"/>`,
            ["$c", "$q", `<collect name="c" from="$w" componentType="p"/>`],
        ],
        [
            "a collect from an index into a repeat",
            `${pointInP("$c")}<repeat name="r" for="1 2"><p>$q</p></repeat><collect name="c" from="$r[1]" componentType="p"/>`,
            ["$c", "$q", `<collect name="c" from="$r[1]" componentType="p"/>`],
        ],
        [
            "a collect from a name a case declares",
            `${pointInP("$c")}<conditionalContent><case condition="true"><section name="w"><p>$q</p></section></case></conditionalContent><collect name="c" from="$w" componentType="p"/>`,
            ["$c", "$q", `<collect name="c" from="$w" componentType="p"/>`],
        ],
        [
            "a collect of what a collect collects",
            `${pointInP("$c")}<section name="v"><p>$q</p></section><section name="w"><collect from="$v" componentType="p"/></section><collect name="c" from="$w" componentType="p"/>`,
            ["$c", "$q", `<collect name="c" from="$w" componentType="p"/>`],
        ],
        [
            "a list of points collected from an extend of the graph holding the point",
            `<graph name="g"><point name="a">(1,2)<label>$c</label></point></graph><graph name="h" extend="$g"/><collect name="c" from="$h" componentType="point"/>`,
            ["$c", `<collect name="c" from="$h" componentType="point"/>`],
        ],
        [
            "an index into an extend of a repeat",
            `${pointInP("$r2[1]")}<repeat name="r" for="1 2"><p>$q</p></repeat><repeat name="r2" extend="$r"/>`,
            ["$r2[1]", "$q"],
        ],
        [
            "an index into an extend of a collect",
            `${pointInP("$c2[1]")}<section name="w"><p>$q</p></section><collect name="c" from="$w" componentType="p"/><collect name="c2" extend="$c"/>`,
            ["$c2[1]", "$q", `<collect name="c" from="$w" componentType="p"/>`],
        ],
    ] as [string, string, string[]][]) {
        it(
            `is a cycle at load through ${how} (NAMES-1.7, DIAGNOSTICS-1.1)`,
            {
                tags: [
                    ...principle("NAMES-1.7", "DIAGNOSTICS-1.1"),
                    "internal",
                ],
            },
            async () => {
                const { errors, rest } = await cyclesAtLoadAndRest(
                    doenetML,
                    references,
                );
                expect(errors).eqls(cyclesAt(doenetML, references));
                expect(rest).eq("rest");
            },
        );
    }

    for (const [what, doenetML] of [
        [
            "a list of points collected, holding the point",
            `<graph name="g"><point name="a">(1,2)<label>$c</label></point><point>(3,4)</point></graph><collect name="c" from="$g" componentType="point"/>`,
        ],
        [
            "a collect of texts holding $q",
            `${pointInP("$c")}<collect name="c" from="$w" componentType="text"/><section name="w"><text>$q</text></section>`,
        ],
        [
            "a list of points collected, holding a copy of the point",
            `${graph("$c")}<collect name="c" from="$w" componentType="point"/><graph name="w"><point name="b" copy="$a"/></graph>`,
        ],
        [
            "a list of points collected from an extend of a group holding the point",
            `<graph><group name="gg"><point name="a">(1,2)<label>$c</label></point></group></graph><graph name="k"><group extend="$gg"/></graph><collect name="c" from="$k" componentType="point"/>`,
        ],
        [
            "a list of points collected from a copy of the graph holding the point",
            `<graph name="g"><point name="a">(1,2)<label>$c</label></point></graph><graph name="h" copy="$g"/><collect name="c" from="$h" componentType="point"/>`,
        ],
        [
            "a collect from two references, which collects nothing",
            `${pointInP("$c")}<section name="w"><p>$q</p></section><section name="v"/><collect name="c" from="$v $w" componentType="p"/>`,
        ],
    ]) {
        it(
            `is no cycle: ${what} (NAMES-1.7)`,
            { tags: principle("NAMES-1.7") },
            async () => {
                const { errors, rest } = await errorsAndRest(doenetML);
                expect(errors).eqls([]);
                expect(rest).eq("rest");
            },
        );
    }
});

describe("What a sort, a shuffle, a collect or a module makes, in the label of a point (review 6) @group2", async () => {
    const pointInP = (inLabel: string) =>
        `<p name="q">Q<point name="a">(1,2)<label>${inLabel}</label></point></p>`;
    const graph = (inLabel: string) =>
        `<graph><point name="a">(1,2)<label>${inLabel}</label></point></graph>`;
    const sortOfExtend = `<sort name="s" sortByProp="x"><point extend="$a"/><point>(0,0)</point></sort>`;

    // Each loaded with a false `doenet-e0005` before (review 6), and runs
    // clean with the load check off; `main` loads it clean.
    for (const [what, doenetML, principles] of [
        [
            "a sort of points holding an extend of the point, which the label reads as values",
            `${graph("$s")}${sortOfExtend}`,
            ["NAMES-1.7", "VALUES-1.1"],
        ],
        [
            "an extend of that sort",
            `${graph("$s2")}${sortOfExtend}<sort name="s2" extend="$s"/>`,
            ["NAMES-1.7", "VALUES-1.1"],
        ],
        [
            "a sort holding an index into a repeat holding an extend of the point",
            `${graph("$s")}<repeat name="r" for="1"><point extend="$a"/></repeat><sort name="s" sortByProp="x">$r[1]<point>(0,0)</point></sort>`,
            ["NAMES-1.7", "VALUES-1.1"],
        ],
        [
            "a collect of points, not a list, holding an extend of the point",
            `${graph("$c")}<graph name="h"><point extend="$a"/></graph><collect name="c" from="$h" componentType="point" styleNumber="2"/>`,
            ["NAMES-1.7", "VALUES-1.1"],
        ],
        [
            "a list of texts sorted, holding $q",
            `${pointInP("$s")}<sort name="s"><text>$q</text><text>b</text></sort>`,
            ["NAMES-1.7", "VALUES-1.1"],
        ],
        [
            "a sort in error (`doenet-e0080`) holding $q",
            `${pointInP("$s")}<sort name="s"><p>$q</p><p>b</p></sort>`,
            ["NAMES-1.7", "LISTS-2.5"],
        ],
        [
            "a collect from a sort in error holding $q",
            `${pointInP("$c")}<sort name="w"><p>$q</p><p>b</p></sort><collect name="c" from="$w" componentType="p"/>`,
            ["NAMES-1.7", "LISTS-2.5"],
        ],
        [
            "an extend of a module setting a module attribute (`doenet-e0060`)",
            `${pointInP("$m2")}<module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><p>$q $t</p></module><module extend="$m" t="y" name="m2"/>`,
            ["NAMES-1.7"],
        ],
        [
            "an extend of an extend of a module setting a module attribute (`doenet-e0060`)",
            `${pointInP("$m3")}<module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><p>$q $t</p></module><module name="m2" extend="$m"/><module name="m3" extend="$m2" t="y"/>`,
            ["NAMES-1.7"],
        ],
    ] as [string, string, Parameters<typeof principle>][]) {
        it(
            `is no cycle: ${what} (${principles.join(", ")})`,
            { tags: [...principle(...principles), "internal"] },
            async () => {
                const { errors, rest } = await cyclesAtLoadAndRest(
                    doenetML,
                    [],
                );
                expect(
                    errors.filter((error) => error.startsWith("doenet-e0005")),
                ).eqls([]);
                expect(rest).eq("rest");
            },
        );
    }

    // Each runs away with the load check off, as on `main`.
    for (const [how, doenetML, references] of [
        [
            "a sort, by a property, of texts holding $q",
            `${pointInP("$s")}<sort name="s" sortByProp="text"><text>$q</text><text>b</text></sort>`,
            ["$s", "$q"],
        ],
        [
            "an extend of a module setting none of its module attributes",
            `${pointInP("$m2")}<module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><p>$q $t</p></module><module name="m2" extend="$m"/>`,
            ["$m2", "$q", `<module name="m2" extend="$m"/>`],
        ],
        [
            "an extend of an extend of a module setting none of its module attributes",
            `${pointInP("$m3")}<module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><p>$q $t</p></module><module name="m2" extend="$m"/><module name="m3" extend="$m2"/>`,
            [
                "$m3",
                "$q",
                `<module name="m2" extend="$m"/>`,
                `<module name="m3" extend="$m2"/>`,
            ],
        ],
    ] as [string, string, string[]][]) {
        it(
            `is a cycle at load through ${how} (NAMES-1.7, DIAGNOSTICS-1.1)`,
            {
                tags: [
                    ...principle("NAMES-1.7", "DIAGNOSTICS-1.1"),
                    "internal",
                ],
            },
            async () => {
                const { errors, rest } = await cyclesAtLoadAndRest(
                    doenetML,
                    references,
                );
                expect(errors).eqls(cyclesAt(doenetML, references));
                expect(rest).eq("rest");
            },
        );
    }
});
