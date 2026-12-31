import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { updateMathInputValue, updateValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An index that names nothing (#2407). NAMES-1.3: "An index of 0, a negative
 * index, or one past the end names nothing", and VALUES-1.2: a reference with
 * nothing to read is missing, never a value. The rule for reporting it:
 *
 * - An index below 1 names nothing whatever the length. Written as a number
 *   right after a name (`$l[0]`), the DoenetML alone decides it, so it is the
 *   error `doenet-e0104` at load, in its place (DIAGNOSTICS-2.7). Any other is one
 *   warning, `doenet-w0104` (an info if the index can change), quoting the
 *   whole reference: an index from a value, or one after a property
 *   (`$P.xs[0]`), which is resolved as the document runs (#2674 lists it as
 *   remaining).
 * - An index past the end is silent, literal or dynamic, since the length of a
 *   list can change (#1499).
 * - An index that cannot be applied at all (`$n.value[1]`) is `doenet-w0100`,
 *   and shows a blank rather than the value it was written on.
 */
const preamble = `<mathList name="l">1 2 3</mathList><number name="n">5</number><point name="P">(1,2)</point>`;

async function shownAndReported(body: string) {
    const doenetML = `${preamble}${body}`;
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const text =
        stateVariables[await resolvePathToNodeIdx("p")].stateValues.text;
    const { errors, infos, ...all } = getDiagnosticsByType(core);
    // the deprecation of each typed list tag written is checked apart
    const warnings = besideTypedListTagDeprecations(all.warnings, doenetML);
    return { text, warnings, errors, infos, doenetML };
}

/**
 * Tests whose expectations DIAGNOSTICS-2.7 changed, by what each checks: an error the
 * DoenetML decides, reported at load (`errorAtLoad`); the info of a tag whose
 * index names nothing, kept beside an error elsewhere (`infoBesideError`).
 */
const errorAtLoad = [
    ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-1.1"),
    "changed",
];
const infoBesideError = [...principle("DIAGNOSTICS-2.1"), "changed"];

/**
 * `body` in a paragraph `p`, with any `<number>` or `<repeatForSequence>` the
 * index needs written before it, so that only the reference is in `p`.
 */
function inParagraph(body: string) {
    const at = body.lastIndexOf(">[");
    return at === -1
        ? `<p name="p">${body}</p>`
        : `${body.slice(0, at + 1)}<p name="p">${body.slice(at + 1)}</p>`;
}

describe("An index that names nothing @group4", async () => {
    it(
        "is an error in its place when written as a number below 1, and otherwise shows a blank with one coded warning, or info for an index that can change, quoting the whole reference (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2, DIAGNOSTICS-1.1)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.2",
                    "DIAGNOSTICS-1.1",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
            ],
        },
        async () => {
            const cases: {
                body: string;
                reference: string;
                canChange?: boolean;
                /** Decided by the DoenetML alone: the error at load (DIAGNOSTICS-2.7). */
                atLoad?: boolean;
            }[] = [
                { body: `[$l[0]]`, reference: "$l[0]", atLoad: true },
                { body: `[$l[-1]]`, reference: "$l[-1]", atLoad: true },
                { body: `[$l[0].x]`, reference: "$l[0].x", atLoad: true },
                // The parentheses are not part of the reference.
                { body: `[$(l[0])]`, reference: "$l[0]", atLoad: true },
                // an index from a component that cannot change is decided by
                // the DoenetML, as a literal index is
                {
                    body: `<number name="i">0</number>[$l[$i]]`,
                    reference: "$l[$i]",
                },
                {
                    body: `<number name="i">-1</number>[$l[$i]]`,
                    reference: "$l[$i]",
                },
                {
                    body: `<mathInput name="i" prefill="0"/>[$l[$i]]`,
                    reference: "$l[$i]",
                    canChange: true,
                },
                {
                    body: `<mathInput name="i" prefill="-1"/>[$l[$i]]`,
                    reference: "$l[$i]",
                    canChange: true,
                },
                { body: `[$P.xs[0]]`, reference: "$P.xs[0]" },
                {
                    body: `<number name="i">0</number>[$P.xs[$i]]`,
                    reference: "$P.xs[$i]",
                },
                {
                    body: `<mathInput name="i" prefill="0"/>[$P.xs[$i]]`,
                    reference: "$P.xs[$i]",
                    canChange: true,
                },
                { body: `[$n.value[0]]`, reference: "$n.value[0]" },
                {
                    body: `<repeatForSequence name="r" length="3" valueName="v"><text>$v</text></repeatForSequence>[$r[0]]`,
                    reference: "$r[0]",
                    atLoad: true,
                },
            ];

            for (const {
                body,
                reference,
                canChange = false,
                atLoad = false,
            } of cases) {
                const { text, warnings, errors, infos } =
                    await shownAndReported(inParagraph(body));
                if (atLoad) {
                    expect(text, body).eq("[]");
                    expect([...warnings, ...infos], body).eqls([]);
                    expect(
                        errors.map((e) => [
                            e.code,
                            e.args.reference,
                            e.args.kind,
                        ]),
                        body,
                    ).eqls([["doenet-e0104", reference, "index"]]);
                    expect(errors[0].message, body).eq(
                        `\`${reference}\` names nothing: an index written as a number must be a whole number from 1.`,
                    );
                    continue;
                }
                // An index from an input (`$l[$i]`) can change, so it is an
                // info rather than a warning (DIAGNOSTICS-2.2)
                const indexFromValue = canChange;
                const reported = indexFromValue ? infos : warnings;
                expect(text, body).eq("[＿]");
                expect(errors, body).eqls([]);
                expect(indexFromValue ? warnings : infos, body).eqls([]);
                expect(reported.length, body).eq(1);
                expect(reported[0].code, body).eq("doenet-w0104");
                expect(reported[0].args, body).eqls({ reference });
                expect(reported[0].message, body).eq(
                    `No referent found for reference: \`${reference}\``,
                );
            }
        },
    );

    it(
        "marks the reference the author wrote (DIAGNOSTICS-2.4)",
        { tags: [...principle("DIAGNOSTICS-2.4"), "changed"] },
        async () => {
            const { errors, doenetML } = await shownAndReported(
                `<p name="p">[$l[0]]</p>`,
            );
            const { start, end } = errors[0].position!;
            expect(doenetML.substring(start.offset!, end.offset!)).eq("$l[0]");
        },
    );

    it(
        "is the error in an extend or copy attribute, in place of the tag, marked at the reference (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.4",
                    "DIAGNOSTICS-1.1",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
            ],
        },
        async () => {
            // The same reference on a tag is the same error, and the tag is the
            // error, in its place (DIAGNOSTICS-2.7).
            for (const attribute of ["extend", "copy"]) {
                const { text, warnings, errors, doenetML } =
                    await shownAndReported(
                        `<p name="p"><math ${attribute}="$l[0]" /></p>`,
                    );
                expect(text, attribute).eq("");
                expect(warnings, attribute).eqls([]);
                expect(errors.length, attribute).eq(1);
                expect(errors[0].code, attribute).eq("doenet-e0104");
                expect(errors[0].args.reference, attribute).eq("$l[0]");
                const { start, end } = errors[0].position!;
                expect(
                    doenetML.substring(start.offset!, end.offset!),
                    attribute,
                ).eq("$l[0]");
            }
        },
    );

    it("is silent past the end, literal or dynamic", async () => {
        for (const body of [
            `[$l[10]]`,
            `<number name="i">10</number>[$l[$i]]`,
            `[$P.xs[3]]`,
        ]) {
            const { text, warnings, errors, infos } = await shownAndReported(
                inParagraph(body),
            );
            expect(text, body).eq("[＿]");
            expect([...warnings, ...errors, ...infos], body).eqls([]);
        }
    });

    it(
        "is one error for a property that does not exist, with an index as without (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4)",
        { tags: errorAtLoad },
        async () => {
            // A property the referent's type does not have is a mistake in what
            // the author wrote (DIAGNOSTICS-2.2, #2434 item 1, #2450), and the DoenetML
            // alone decides it, so it is one `doenet-e0106` at load, in its place
            // (DIAGNOSTICS-2.7), quoting the reference, whatever index follows it: the index
            // is applied only to a property that exists.
            for (const { body, reference } of [
                { body: `[$n.nonexistent]`, reference: "$n.nonexistent" },
                { body: `[$n.nonexistent[1]]`, reference: "$n.nonexistent[1]" },
                { body: `[$n.nonexistent[0]]`, reference: "$n.nonexistent[0]" },
                { body: `[$P.nonexistent[0]]`, reference: "$P.nonexistent[0]" },
            ]) {
                const { text, warnings, errors, infos } =
                    await shownAndReported(inParagraph(body));
                expect(text, body).eq("[]");
                expect([...warnings, ...infos], body).eqls([]);
                expect(errors.length, body).eq(1);
                expect(errors[0].code, body).eq("doenet-e0106");
                expect(errors[0].message, body).contain(reference);
            }
        },
    );

    it("warns for a property that does not exist after an index into picks or iterations", async () => {
        // The index is resolved at run time, and what follows it is a
        // property of what it picks, not a name of the document. A one-pick
        // select stands for its pick (CHOICES-1.8), so the property follows `$s`.
        for (const { body, reference } of [
            {
                body: `<select name="s"><option><math name="x">1</math></option></select>[$s.nonexistent]`,
                reference: "$s.nonexistent",
            },
            {
                body: `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select>[$s[2].nonexistent]`,
                reference: "$s[2].nonexistent",
            },
            {
                body: `<repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence>[$r[1].nonexistent]`,
                reference: "$r[1].nonexistent",
            },
        ]) {
            const { text, warnings, errors, infos } = await shownAndReported(
                inParagraph(body),
            );
            expect(text, body).eq("[＿]");
            expect([...errors, ...infos], body).eqls([]);
            expect(
                warnings.map((w) => w.code),
                body,
            ).eqls(["doenet-w0104"]);
            expect(warnings[0].message, body).contain(reference);
        }

        // On a tag, as for `<math extend="$n.nonexistent"/>`, it is the same
        // warning and the tag is missing, and a property the iteration's math
        // has is made.
        const onTag = await shownAndReported(
            `<repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence><p name="p">[<math extend="$r[1].nonexistent"/>][<math extend="$r[2].value"/>]</p>`,
        );
        expect(onTag.text).eq("[＿][2]");
        expect([...onTag.errors, ...onTag.infos]).eqls([]);
        expect(onTag.warnings.map((e) => e.code)).eqls(["doenet-w0104"]);
        expect(onTag.warnings[0].message).contain("$r[1].nonexistent");

        // A property the picked component has, or a name, stays silent.
        const { text, warnings, errors, infos } = await shownAndReported(
            inParagraph(
                `<select name="s"><option><math name="x">1</math></option></select>[$s.value][$s.x]`,
            ),
        );
        expect(text).eq("[1][1]");
        expect([...warnings, ...errors, ...infos]).eqls([]);
    });

    it(
        "leaves a property the type has, with no value now, silent",
        { tags: principle("VALUES-1.2") },
        async () => {
            // VALUES-1.2: the referent's type has the property, which is missing now.
            for (const body of [`[$P.z]`, `[$P.xs[3]]`]) {
                const { text, warnings, errors, infos } =
                    await shownAndReported(inParagraph(body));
                expect(text, body).eq("[＿]");
                expect([...warnings, ...errors, ...infos], body).eqls([]);
            }

            // A list with no limit has the property `maxNumber`. (A
            // `<collect>`'s `maxNumber` is an attribute, not a property, LISTS-2.3.)
            const { warnings, errors, infos } = await shownAndReported(
                `<mathList name="c">1 2</mathList><p name="p">[$c.maxNumber]</p>`,
            );
            expect([...warnings, ...errors, ...infos]).eqls([]);
        },
    );

    it(
        "is an error for a property a function does not have, in an evaluation (DIAGNOSTICS-2.1)",
        { tags: errorAtLoad },
        async () => {
            // `x` is not a name in the document and `<function>` has no
            // property `x`, so `$$f.x(2)` names a property that does not exist.
            const { text, warnings, errors, infos } = await shownAndReported(
                `<function name="f">t^2</function><p name="p">[$$f.x(2)]</p>`,
            );
            expect(text).eq("[]");
            expect([...warnings, ...infos]).eqls([]);
            expect(errors.map((w) => w.code)).eqls(["doenet-e0106"]);
            expect(errors[0].message).contain("$$f.x");
        },
    );

    it(
        "past the end and back, in a group shown by a reference, live and after a reload",
        { tags: principle("DIAGNOSTICS-2.6", "DIAGNOSTICS-1.1") },
        async () => {
            // The reference kept replacing its blank with a new one, so it and
            // the group's copy queued each other until the loop check made the
            // copy `doenet-e0005`, which stayed once the index came back
            // (Doenet/DoenetML#2643 item 2; DIAGNOSTICS-2.5, DIAGNOSTICS-2.6, DIAGNOSTICS-1.1).
            const doenetML = `<mathInput name="mi" prefill="1"/><mathList name="ls">1 2</mathList>
<number name="i">$mi</number><group name="s">$ls[$i]</group><p name="p">$s</p>`;
            const { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({ doenetML });

            async function shown(c: any, resolve: typeof resolvePathToNodeIdx) {
                const stateVariables = await c.returnAllStateVariables(
                    false,
                    true,
                );
                const { errors, warnings: allWarnings } =
                    getDiagnosticsByType(c);
                // the deprecation of each typed list tag written is checked apart
                const warnings = besideTypedListTagDeprecations(
                    allWarnings,
                    doenetML,
                );
                return {
                    text: stateVariables[await resolve("p")].stateValues.text,
                    errors: errors.map((d) => d.code),
                    warnings: warnings.map((d) => d.code),
                };
            }

            for (const [value, text] of [
                ["2", "2"],
                ["5", "＿"],
                ["1", "1"],
                ["3", "＿"],
                ["2", "2"],
            ]) {
                await updateMathInputValue({
                    latex: value,
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                const expected = { text, errors: [], warnings: [] };
                expect(await shown(core, resolvePathToNodeIdx), value).eqls(
                    expected,
                );
                await core.saveImmediately();
                const reloaded = await createTestCore({
                    doenetML,
                    initialState: scoreState.state,
                });
                expect(
                    await shown(reloaded.core, reloaded.resolvePathToNodeIdx),
                    `${value}, after a reload`,
                ).eqls(expected);
            }
        },
    );

    it(
        "gives an info while a dynamic index is 0, and none once it names an entry",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const doenetML = `${preamble}<mathInput name="i" prefill="2" /><p name="p">[$l[$i]]</p>`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            async function text() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text;
            }

            expect(await text()).eq("[2]");
            expect(
                besideTypedListTagDeprecations(
                    getDiagnosticsByType(core).warnings,
                    doenetML,
                ),
            ).eqls([]);

            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text()).eq("[＿]");
            // an info, as the index comes from a value that can change (DIAGNOSTICS-2.2)
            const { warnings: allWarnings, infos } = getDiagnosticsByType(core);
            // the deprecation of each typed list tag written is checked apart
            const warnings = besideTypedListTagDeprecations(
                allWarnings,
                doenetML,
            );
            expect(warnings).eqls([]);
            const indexInfos = infos.filter((d) => d.code === "doenet-w0104");
            expect(indexInfos.length).eq(1);
            expect(indexInfos[0].args).eqls({ reference: "$l[$i]" });

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text()).eq("[3]");
            // and goes away once the index names an entry
            expect(
                getDiagnosticsByType(core).infos.filter(
                    (d) => d.code === "doenet-w0104",
                ),
            ).eqls([]);
        },
    );

    it("shows a blank for an index on a property that is not an array", async () => {
        // It used to show `5` while warning that the index cannot be used.
        const { text, warnings, errors, infos } = await shownAndReported(
            `<p name="p">[$n.value[1]]</p>`,
        );
        expect(text).eq("[＿]");
        expect(errors).eqls([]);
        expect(infos).eqls([]);
        expect(warnings.length).eq(1);
        expect(warnings[0].code).eq("doenet-w0100");
        expect(warnings[0].args).eqls({ reference: "$n.value[1]" });
    });

    it("binds an input to nothing through an index on a property that is not an array", async () => {
        // It used to bind to the whole value, so typing changed `n`.
        const doenetML = `${preamble}<mathInput name="mi" bindValueTo="$n.value[1]" /><p name="p">$mi, $n</p>`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }

        expect(await text()).eq("＿, 5");
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await text()).eq("7, 5");
        expect(
            besideTypedListTagDeprecations(
                getDiagnosticsByType(core).warnings,
                doenetML,
            ).map((w) => w.code),
        ).eqls(["doenet-w0100"]);
    });

    it("gives an action a target with an index below 1 nothing to change", async () => {
        const doenetML = `${preamble}<updateValue name="u" target="$P.xs[0]" newValue="9" /><p name="p">$P</p>`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });

        // Read before anything else is evaluated: asking for every state
        // variable resolves the target again, which repeats the index
        // warning, as it repeats `doenet-w0100` for an index that cannot be
        // applied.
        const { warnings: allWarnings } = getDiagnosticsByType(core);
        // the deprecation of each typed list tag written is checked apart
        const warnings = besideTypedListTagDeprecations(allWarnings, doenetML);
        expect(warnings.map((w) => w.code)).eqls([
            "doenet-w0104",
            "doenet-w0044",
        ]);
        expect(warnings[0].args).eqls({ reference: "$P.xs[0]" });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("(1, 2)");
    });

    it(
        "codes a name that names nothing, quoting the whole reference (DIAGNOSTICS-2.1)",
        { tags: errorAtLoad },
        async () => {
            // The resolver's warning used to quote the path only up to its first
            // index, with no code.
            for (const reference of ["$nothing", "$nothing.x[2]"]) {
                const { text, warnings, errors } = await shownAndReported(
                    `<p name="p">[${reference}]</p>`,
                );
                expect(text, reference).eq("[]");
                expect(warnings, reference).eqls([]);
                expect(errors.length, reference).eq(1);
                expect(errors[0].code, reference).eq("doenet-e0104");
                expect(errors[0].args.reference, reference).eq(reference);
            }
        },
    );

    it(
        "keeps the info of a tag whose child has an error of its own (DIAGNOSTICS-2.1)",
        { tags: infoBesideError },
        async () => {
            // A warning in what is written in the tag says nothing about its
            // index; one in its reference (`$l[$nothing]`) does. The index is
            // past the iterations of a repeat: after a `<group>`, it would name
            // nothing by a warning of its own (NAMES-1.3). A `copy`, as an extend of a
            // value can't be given children (REFERENCES-1.9).
            const { warnings, errors, infos } = await shownAndReported(
                `<mathInput name="i" prefill="5"/><repeat name="pg" for="a b" valueName="v"><text>$v</text></repeat><p name="p"><text copy="$pg[$i]">$nothing</text><math extend="$l[$nothing]"/></p>`,
            );
            expect(warnings).eqls([]);
            expect(errors.map((w) => w.args.reference)).eqls([
                "$nothing",
                "$nothing",
            ]);
            expect(infos.map((i) => [i.code, i.args?.source])).eqls([
                ["doenet-i0054", "$pg[$i]"],
            ]);
        },
    );

    it(
        "keeps the info of a tag with an error in another attribute (DIAGNOSTICS-2.1)",
        { tags: infoBesideError },
        async () => {
            // Only a warning at the reference the tag is made from says why its
            // index names nothing; `displayDigits="$nothing"` does not.
            const { warnings, errors, infos } = await shownAndReported(
                `<p name="p"><math extend="$l[5]" displayDigits="$nothing"/></p>`,
            );
            expect(warnings).eqls([]);
            expect(errors.map((w) => w.args.reference)).toContainEqual(
                "$nothing",
            );
            expect(infos.map((i) => [i.code, i.args?.source])).eqls([
                ["doenet-i0054", "$l[5]"],
            ]);
        },
    );

    it(
        "reads the reference of a tag whatever the case of its attribute (DIAGNOSTICS-2.1)",
        { tags: errorAtLoad },
        async () => {
            // `Extend` is applied as `extend` for now, with a warning that names
            // are case-sensitive (NAMES-1.1): the warning in its index says why the
            // index names nothing, as for the lowercase attribute.
            for (const attribute of ["extend", "Extend", "COPY"]) {
                const { warnings, errors, infos } = await shownAndReported(
                    `<p name="p"><math ${attribute}="$l[$nothing]"/></p>`,
                );
                expect(
                    errors.map((w) => w.code),
                    attribute,
                ).eqls(["doenet-e0104"]);
                expect(
                    warnings.map((w) => w.code),
                    attribute,
                ).eqls(attribute === "extend" ? [] : ["doenet-w0197"]);
                expect(infos, attribute).eqls([]);
            }
        },
    );

    it(
        "codes a name that names more than one thing (DIAGNOSTICS-2.1)",
        { tags: errorAtLoad },
        async () => {
            const { text, warnings, errors } = await shownAndReported(
                `<group><text name="t">a</text><text name="t">b</text></group><p name="p">[$t]</p>`,
            );
            expect(text).eq("[]");
            expect(warnings).eqls([]);
            expect(errors.length).eq(1);
            expect(errors[0].code).eq("doenet-e0105");
            expect(errors[0].args).eqls({ reference: "$t" });
        },
    );

    it(
        "codes a name in an extend attribute that names more than one thing, as the error (DIAGNOSTICS-2.1)",
        { tags: errorAtLoad },
        async () => {
            // The resolver gives no path for more than one referent, so the
            // reference is quoted from where it is marked, inside the attribute.
            // On a tag it is the same error, and the tag is the error, in its
            // place (DIAGNOSTICS-2.7).
            const { text, errors, warnings, doenetML } = await shownAndReported(
                `<group><text name="t">a</text><text name="t">b</text></group><p name="p"><text extend="$t" /></p>`,
            );
            expect(text).eq("");
            expect(warnings).eqls([]);
            expect(errors.length).eq(1);
            expect(errors[0].code).eq("doenet-e0105");
            expect(errors[0].args).eqls({ reference: "$t" });
            const { start, end } = errors[0].position!;
            expect(doenetML.substring(start.offset!, end.offset!)).eq("$t");
        },
    );
});
