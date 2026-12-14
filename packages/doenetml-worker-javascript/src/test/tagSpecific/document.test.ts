import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { submitAnswer, updateMathInputValue } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Document tag tests @group4", async () => {
    it("get 1 for document credit with nothing", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <number extend="$_document1.creditAchieved" name="docCa" />

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                .value,
        ).eq(1);
    });

    it(
        "document credit when have problem with nothing",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <number extend="$_document1.creditAchieved" name="docCa" />
  <p><answer name="ans">x</answer></p>
  <problem>
    <title>Problem with nothing</title>
  </problem>

  `,
            });

            // The problem has nothing to weigh, so it is not one of the
            // document's scored parts: the answer is the only one.
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(0);

            let mathInputIdx =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                    .inputChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "x",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(1);
        },
    );

    it(
        "get document credit even when have composites as a siblings",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <number extend="$_document1.creditAchieved" name="docCa" />
  <setup>
    <math name="m1">x</math>
  </setup>
  <group>
    <math name="m2">$m1</math>
  </group>
  <p><answer name="ans"><award>$m2</award></answer></p>

  `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(0);

            let mathInputIdx =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                    .inputChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "x",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(1);
        },
    );

    it(
        `component credit achieved, don't skip weight 0`,
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <number extend="$_document1.creditAchieved" name="docCa" />
  <p>x: <answer name="x">x</answer></p>
  <p>a: <answer name="a" weight="0">a</answer></p>
  <problem>
    <p>y: <answer name="y">y</answer></p>
  </problem>
  <problem weight="0">
    <p>b: <answer name="b">b</answer></p>
  </problem>
  <problem>
    <p>z: <answer name="z">z</answer></p>
  </problem>

  `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(0);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([0, 0, 0, 0, 0]);

            let mathInputXIdx =
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .inputChildren[0].componentIdx;
            let mathInputYIdx =
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .inputChildren[0].componentIdx;
            let mathInputZIdx =
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .inputChildren[0].componentIdx;
            let mathInputAIdx =
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .inputChildren[0].componentIdx;
            let mathInputBIdx =
                stateVariables[await resolvePathToNodeIdx("b")].stateValues
                    .inputChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "x",
                componentIdx: mathInputXIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("x"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .creditAchieved,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(1 / 3);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([1, 0, 0, 0, 0]);

            await updateMathInputValue({
                latex: "a",
                componentIdx: mathInputAIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("a")].stateValues
                    .creditAchieved,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(1 / 3);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([1, 1, 0, 0, 0]);

            await updateMathInputValue({
                latex: "y",
                componentIdx: mathInputYIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("y"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .creditAchieved,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(2 / 3);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([1, 1, 1, 0, 0]);

            await updateMathInputValue({
                latex: "b",
                componentIdx: mathInputBIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("b")].stateValues
                    .creditAchieved,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(2 / 3);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([1, 1, 1, 1, 0]);

            await updateMathInputValue({
                latex: "z",
                componentIdx: mathInputZIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("z"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .creditAchieved,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("docCa")].stateValues
                    .value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .stateValues.componentCreditAchieved,
            ).eqls([1, 1, 1, 1, 1]);
        },
    );

    it(
        "explicit document tag, ignore outer blank strings",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `

  <document>a</document>



  `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(Object.keys(stateVariables).length).eq(1);

            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .activeChildren,
            ).eqls(["a"]);
        },
    );

    // Regression for #1147 (half 2): the implicit `<document>` previously
    // declared a `description` child group and a `description` state
    // variable that read `text` from any `<description>` child. Because
    // `<description>` (which extends `BlockComponent`) has no `text` state
    // variable, any document that contained a `<description>` as a direct
    // child crashed during dependency setup with
    // "Unknown state variable text of <idx>". Standalone `<description>`
    // tripped this most visibly. The legacy `document.description` state
    // variable was never consumed; both the state variable and the
    // `description` child group have been removed, so a `<description>`
    // anywhere in a document now resolves cleanly.
    it("standalone <description> does not crash", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<description>hello world</description>`,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        // The document resolves; `<description>` ends up as a generic
        // active child of the implicit document rather than being lifted
        // through a `description` child group.
        const documentIdx = await resolvePathToNodeIdx("_document1");
        expect(stateVariables[documentIdx].componentType).eq("document");
    });

    // i18n Phase 0 (#1515): `<document lang>` declares the content's language.
    // Precedence is authored `lang` > the locale the hosting page supplied via
    // `setLocaleData` > "en" — the author knows what language they wrote in,
    // the host only knows what it would prefer to receive.
    describe("document lang / locale", () => {
        /** The state values of the document at `path`, from a fresh core. */
        async function documentStateValues(
            doenetML: string,
            documentLocale?: string,
            path = "_document1",
        ) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                documentLocale,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(path)].stateValues;
        }

        async function localeOf(
            doenetML: string,
            documentLocale?: string,
            path = "_document1",
        ): Promise<string> {
            return (await documentStateValues(doenetML, documentLocale, path))
                .locale;
        }

        it("defaults to en", async () => {
            expect(await localeOf(`<p>hello</p>`)).eq("en");
        });

        it("uses the host locale when the document declares none", async () => {
            expect(await localeOf(`<p>hola</p>`, "es-MX")).eq("es-MX");
        });

        it("lets an authored lang override the host locale", async () => {
            expect(
                await localeOf(
                    `<document lang="fr"><p>bonjour</p></document>`,
                    "es-MX",
                ),
            ).eq("fr");
        });

        it("normalizes a hand-typed tag to canonical casing", async () => {
            // Authors type `lang` by hand; `es-mx` has to negotiate against
            // the `es-MX` catalog the same as the canonical form.
            expect(
                await localeOf(`<document lang="ES-mx"><p>hola</p></document>`),
            ).eq("es-MX");
        });

        it("matches the attribute name case-insensitively", async () => {
            // The viewer reads `lang` straight off the DAST to label the
            // rendered wrapper, and the DAST preserves the author's casing
            // while the core lowercases before matching. Both sides therefore
            // have to accept `Lang`, or the wrapper's `lang` attribute and
            // `document.locale` would disagree — see the matching test in
            // `@doenet/doenetml`'s `documentLang.test.ts`.
            expect(
                await localeOf(
                    `<document Lang="fr"><p>bonjour</p></document>`,
                    "es-MX",
                ),
            ).eq("fr");
        });

        it("ignores a blank lang and falls back", async () => {
            expect(
                await localeOf(`<document lang=" "><p>hi</p></document>`, "de"),
            ).eq("de");
        });

        it("lets a nested document inherit from its ancestor", async () => {
            // An inner document that declares nothing follows the language it
            // is embedded in rather than jumping back to the host's locale.
            const doenetML = `<document lang="fr"><document name="inner"><p>bonjour</p></document></document>`;
            expect(await localeOf(doenetML, "es-MX", "inner")).eq("fr");
        });

        it("treats a blank lang on a nested document as absent", async () => {
            const doenetML = `<document lang="fr"><document name="inner" lang=" "><p>bonjour</p></document></document>`;
            expect(await localeOf(doenetML, "es-MX", "inner")).eq("fr");
        });

        it("lets a nested document declare its own lang", async () => {
            const doenetML = `<document lang="fr"><document name="inner" lang="de"><p>guten Tag</p></document></document>`;
            expect(await localeOf(doenetML, "es-MX", "inner")).eq("de");
        });

        // i18n (#1546): the tag the section renderer turns into a `lang`
        // attribute. Unlike `locale`, which always has a tag, this one is null
        // wherever the DOM should say nothing — on the outermost document,
        // whose language the viewer puts on the wrapper around the whole
        // activity, and on any nested document that would only re-assert the
        // language already in effect around it.
        describe("renderedLang", () => {
            async function renderedLangOf(
                doenetML: string,
                documentLocale?: string,
                path = "_document1",
            ): Promise<string | null> {
                return (
                    await documentStateValues(doenetML, documentLocale, path)
                ).renderedLang;
            }

            it(
                "is null on the outermost document",
                { tags: ["internal"] },
                async () => {
                    // Its language is the wrapper's job; emitting it here as well
                    // would say nothing new.
                    expect(
                        await renderedLangOf(
                            `<document lang="fr"><p>bonjour</p></document>`,
                            "es-MX",
                        ),
                    ).eq(null);
                },
            );

            it(
                "is null on a nested document that inherits",
                { tags: ["internal"] },
                async () => {
                    const doenetML = `<document lang="fr"><document name="inner"><p>bonjour</p></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        null,
                    );
                },
            );

            it(
                "labels a nested document in another language",
                { tags: ["internal"] },
                async () => {
                    const doenetML = `<document lang="fr"><document name="inner" lang="de"><p>guten Tag</p></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        "de",
                    );
                },
            );

            it(
                "is null when a nested document restates the same language",
                { tags: ["internal"] },
                async () => {
                    // Normalized before the comparison, so the author's casing
                    // cannot turn a restatement into a difference.
                    const doenetML = `<document lang="fr"><document name="inner" lang="FR"><p>bonjour</p></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        null,
                    );
                },
            );

            it(
                "is null when a nested document restates the host's locale",
                { tags: ["internal"] },
                async () => {
                    // The host's locale reaches the DOM on the wrapper, so an inner
                    // document that names it again changes nothing.
                    const doenetML = `<document><document name="inner" lang="es-MX"><p>hola</p></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        null,
                    );
                },
            );

            it(
                "is null when a nested document restates the default English",
                { tags: ["internal"] },
                async () => {
                    // An undeclared activity is rendered in English and its
                    // wrapper says so, so an inner `lang="en"` adds nothing.
                    const doenetML = `<document><document name="inner" lang="en"><p>hello</p></document></document>`;
                    expect(
                        await renderedLangOf(doenetML, undefined, "inner"),
                    ).eq(null);
                },
            );

            it(
                "labels a nested document in a language other than the host's",
                { tags: ["internal"] },
                async () => {
                    const doenetML = `<document><document name="inner" lang="es"><p>hola</p></document></document>`;
                    expect(await renderedLangOf(doenetML, "fr", "inner")).eq(
                        "es",
                    );
                },
            );

            it(
                "follows the language in effect through intervening documents",
                { tags: ["internal"] },
                async () => {
                    const doenetML = `<document lang="fr"><document name="mid"><document name="inner" lang="de"><p>guten Tag</p></document></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "mid")).eq(
                        null,
                    );
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        "de",
                    );
                },
            );

            it(
                "labels a nested document that returns to an outer language",
                { tags: ["internal"] },
                async () => {
                    // The middle document changed the language, so the innermost
                    // has to say it is back to French even though the outermost
                    // document declared it.
                    const doenetML = `<document lang="fr"><document name="mid" lang="de"><document name="inner" lang="fr"><p>bonjour</p></document></document></document>`;
                    expect(await renderedLangOf(doenetML, "es-MX", "inner")).eq(
                        "fr",
                    );
                },
            );
        });
    });

    // An attribute a `<document>` doesn't have is `doenet-e0004`, as on any
    // tag, but the document can't be replaced by the error, as another
    // component is: the attribute is ignored, and the rest of the document
    // renders (DIAGNOSTICS-2.5). It failed to load (#2614 item 1). So does a repeated
    // attribute (`doenet-e0003`), the first one written being kept.
    it(
        "an attribute a document doesn't have is an error at the attribute, and the document loads",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.4",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-2.8",
                ),
                "internal",
            ],
        },
        async () => {
            for (const [doenetML, code, marked] of [
                [
                    `<document foo="bar"><p name="p">hi</p></document>`,
                    "doenet-e0004",
                    `foo="bar"`,
                ],
                [
                    `<document uniqueVariants="false"><p name="p">hi</p></document>`,
                    "doenet-e0004",
                    `uniqueVariants="false"`,
                ],
                [
                    `<document name="d" foo="bar"><p name="p">hi</p></document>`,
                    "doenet-e0004",
                    `foo="bar"`,
                ],
                [
                    // in another case, not a repeat of `name` (NAMES-1.1)
                    `<document name="d" NAME="e"><p name="p">hi</p></document>`,
                    "doenet-e0004",
                    `NAME="e"`,
                ],
            ] as const) {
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
                    doenetML,
                ).eq("hi");
                expect(stateVariables[core.core!.documentIdx].componentType).eq(
                    "document",
                );
                const { errors, warnings } = getDiagnosticsByType(core);
                expect(warnings, doenetML).eqls([]);
                expect(
                    errors.map((error: any) => error.code),
                    doenetML,
                ).eqls([code]);
                const { start, end } = errors[0].position;
                expect(doenetML.slice(start.offset, end.offset), doenetML).eq(
                    marked,
                );
            }
        },
    );

    describe("creditAchievedIfSubmit when nothing is scored", () => {
        // `creditAchievedIfSubmit` is the credit a submission would record. It
        // follows the same rule as `creditAchieved`: a document or section with
        // no scored items, or whose scored items all have weight 0, gets full
        // credit rather than `NaN`. That full credit is the container's own:
        // it carries no weight in the container around it, so it is never
        // credit the reader did not earn.

        async function creditsOf(core, idx: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const { creditAchieved, creditAchievedIfSubmit } =
                stateVariables[idx].stateValues;
            return { creditAchieved, creditAchievedIfSubmit };
        }

        it("a document with no answers", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<p>Nothing to answer here.</p>`,
            });

            expect(
                await creditsOf(core, await resolvePathToNodeIdx("_document1")),
            ).eqls({ creditAchieved: 1, creditAchievedIfSubmit: 1 });
        });

        it(
            "a document whose answers all have weight 0",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
  <p><answer name="ans1" weight="0">x</answer></p>
  <p><answer name="ans2" weight="0">y</answer></p>
  `,
                });
                const docIdx = await resolvePathToNodeIdx("_document1");

                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });

                // A correct response that is not yet submitted changes nothing:
                // the weights are still all 0.
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                await updateMathInputValue({
                    latex: "x",
                    componentIdx:
                        stateVariables[await resolvePathToNodeIdx("ans1")]
                            .stateValues.inputChildren[0].componentIdx,
                    core,
                });

                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });
            },
        );

        it(
            "an empty problem beside a correct answer",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
  <problem name="prob"><p>hi</p></problem>
  <answer name="ans">x</answer>
  `,
                });
                const docIdx = await resolvePathToNodeIdx("_document1");
                const probIdx = await resolvePathToNodeIdx("prob");
                const ansIdx = await resolvePathToNodeIdx("ans");

                // The empty problem has full credit of its own in both, but it has
                // nothing to weigh, so the document is scored on the answer alone.
                expect(await creditsOf(core, probIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });
                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 0,
                    creditAchievedIfSubmit: 0,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                await updateMathInputValue({
                    latex: "x",
                    componentIdx:
                        stateVariables[ansIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });

                // Before submitting, the document's `creditAchievedIfSubmit` is
                // what `creditAchieved` will be once the answer is submitted.
                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 0,
                    creditAchievedIfSubmit: 1,
                });

                await submitAnswer({ componentIdx: ansIdx, core });

                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });
            },
        );

        it(
            "aggregating sections with no answers, or only weight-0 answers",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
  <section name="empty" aggregateScores><p>No answers.</p></section>
  <section name="zero" aggregateScores>
    <p><answer weight="0">x</answer></p>
  </section>
  <section name="outer" aggregateScores>
    <subsection name="inner" aggregateScores><p>No answers.</p></subsection>
    <p><answer name="ans">y</answer></p>
  </section>
  `,
                });

                for (const name of ["empty", "zero", "inner"]) {
                    expect(
                        await creditsOf(core, await resolvePathToNodeIdx(name)),
                        name,
                    ).eqls({ creditAchieved: 1, creditAchievedIfSubmit: 1 });
                }

                // Each has full credit of its own, but none carries weight in the
                // container around it: `outer` is scored on `ans` alone, and so is
                // the document, since `empty` and `zero` weigh nothing beside
                // `outer`.
                const outerIdx = await resolvePathToNodeIdx("outer");
                const docIdx = await resolvePathToNodeIdx("_document1");
                expect(await creditsOf(core, outerIdx)).eqls({
                    creditAchieved: 0,
                    creditAchievedIfSubmit: 0,
                });
                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 0,
                    creditAchievedIfSubmit: 0,
                });

                const ansIdx = await resolvePathToNodeIdx("ans");
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                await updateMathInputValue({
                    latex: "y",
                    componentIdx:
                        stateVariables[ansIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });
                expect(await creditsOf(core, outerIdx)).eqls({
                    creditAchieved: 0,
                    creditAchievedIfSubmit: 1,
                });

                await submitAnswer({ componentIdx: ansIdx, core });
                expect(await creditsOf(core, outerIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });
                expect(await creditsOf(core, docIdx)).eqls({
                    creditAchieved: 1,
                    creditAchievedIfSubmit: 1,
                });
            },
        );

        it(
            "a part with nothing to weigh, nested or not, in the document's items",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
  <p><answer name="a1">x</answer></p>
  <problem name="empty"><p>No answers.</p></problem>
  <problem name="nestedEmpty">
    <section name="innerEmpty" aggregateScores><p>No answers.</p></section>
  </problem>
  <problem name="nestedZero">
    <section aggregateScores><p><answer name="a0" weight="0">z</answer></p></section>
  </problem>
  <problem name="weighted"><p><answer name="a2">y</answer></p></problem>
  `,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const doc =
                    stateVariables[await resolvePathToNodeIdx("_document1")]
                        .stateValues;

                // A problem with no answers, even one holding only an empty
                // section, is not one of the document's items; a problem holding
                // only weight-0 answers, even through a section, is one, with
                // weight 0. Items are numbered without the parts left out.
                expect(
                    doc.scoredDescendants.map(
                        (descendant: any) => descendant.componentIdx,
                    ),
                ).eqls([
                    await resolvePathToNodeIdx("a1"),
                    await resolvePathToNodeIdx("nestedZero"),
                    await resolvePathToNodeIdx("weighted"),
                ]);
                expect(
                    doc.scoredDescendants.map(
                        (descendant: any) => descendant.stateValues.weight,
                    ),
                ).eqls([1, 0, 1]);
                expect(
                    stateVariables[await resolvePathToNodeIdx("nestedEmpty")]
                        .stateValues.scoredDescendants,
                ).eqls([]);
                expect(doc.numScoredDescendants).eq(3);
                expect(doc.componentCreditAchieved).eqls([0, 1, 0]);
                expect(doc.componentNumberByAnswerName).eqls({
                    [await resolvePathToNodeIdx("a1")]: 1,
                    [await resolvePathToNodeIdx("a0")]: 2,
                    [await resolvePathToNodeIdx("a2")]: 3,
                });
                expect(doc.creditAchieved).eq(0);
                expect(doc.creditAchievedIfSubmit).eq(0);
            },
        );
    });

    // The principle: a scored section with no answers in it, or with only
    // `weight="0"` answers, behaves exactly as though the section itself had
    // `weight="0"`. Each document below is built twice, once with the section
    // `S` written without a weight and once with `weight="0"` on it, and every
    // credit the core computes from the scored parts must come out the same:
    // the score, the credit a submission would record, the section-wide
    // button, the parts and their weights, the items the document reports
    // and the item each answer is numbered by. Weighted answers (`c…`) are
    // answered correctly and zero-weight ones (`z…`) wrongly; `u…` are left
    // unanswered.
    describe("a section with nothing to weigh behaves as weight 0", () => {
        const cases: {
            label: string;
            doenetML: string;
            expected?: Record<string, number | null>;
        }[] = [
            {
                label: "beside a weighted answer, under section-wide check work",
                doenetML: `<document name="d" sectionWideCheckWork>
    <answer name="c1">1</answer>
    <problem name="S" W>
      <answer name="z1" weight="0">2</answer>
      <answer name="z2" weight="0">3</answer>
    </problem>
  </document>`,
                // Wrapping the zero-weight answers in a problem does not make
                // them count beside the weighted one, as they would not count
                // unwrapped: the button agrees with the score.
                expected: { score: 1, button: 1 },
            },
            {
                label: "alone, under section-wide check work",
                doenetML: `<document name="d" sectionWideCheckWork>
    <problem name="S" W>
      <answer name="z1" weight="0">2</answer>
      <answer name="z2" weight="0">3</answer>
    </problem>
  </document>`,
                // Nothing anywhere carries weight, so the button weighs the
                // answers equally, while the score has nothing to lose.
                expected: { score: 1, button: 0 },
            },
            {
                label: "beside a zero-weight answer, under section-wide check work",
                doenetML: `<document name="d" sectionWideCheckWork>
    <answer name="z3" weight="0">5</answer>
    <problem name="S" W>
      <answer name="z1" weight="0">2</answer>
      <answer name="z2" weight="0">3</answer>
    </problem>
  </document>`,
            },
            {
                label: "with no answers, beside a weighted answer",
                doenetML: `<document name="d" sectionWideCheckWork>
    <answer name="c1">1</answer>
    <problem name="S" W><p>Prose.</p></problem>
  </document>`,
                expected: { score: 1, items: 1 },
            },
            {
                label: "beside weighted answers and a problem with no answers",
                doenetML: `<document name="d">
    <answer name="c1">1</answer>
    <problem name="S" W><answer name="z1" weight="0">2</answer></problem>
    <problem><p>Prose.</p></problem>
    <answer name="u1">7</answer>
  </document>`,
                expected: { score: 0.5, items: 3 },
            },
            {
                label: "nested in a section with section-wide check work",
                doenetML: `<document name="d">
    <section name="outer" aggregateScores sectionWideCheckWork>
      <answer name="c1">1</answer>
      <subsection name="S" aggregateScores W>
        <answer name="z1" weight="0">2</answer>
      </subsection>
    </section>
    <answer name="u1">7</answer>
  </document>`,
                expected: { score: 0.5, outerButton: 1 },
            },
            {
                label: "as steps of a cascade",
                doenetML: `<document name="d">
    <section name="outer" aggregateScores>
      <cascade>
        <p name="S" W>Prose.</p>
        <p><answer name="c1">1</answer></p>
        <p W><answer name="z1" weight="0">2</answer></p>
        <p><answer name="u1">7</answer></p>
      </cascade>
    </section>
  </document>`,
                expected: { score: 0.5 },
            },
        ];

        async function summarize(doenetML: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const names = [...doenetML.matchAll(/answer name="(\w+)"/g)].map(
                (match) => match[1],
            );
            const answered = names.filter((name) => !name.startsWith("u"));

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of answered) {
                const answerIdx = await resolvePathToNodeIdx(name);
                await updateMathInputValue({
                    latex: name.startsWith("c") ? "1" : "999",
                    componentIdx:
                        stateVariables[answerIdx].stateValues.inputChildren[0]
                            .componentIdx,
                    core,
                });
            }
            for (const name of answered) {
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            stateVariables = await core.returnAllStateVariables(false, true);

            const credits = (stateValues: any) => ({
                creditAchieved: stateValues.creditAchieved,
                creditAchievedIfSubmit: stateValues.creditAchievedIfSubmit,
                creditAchievedForCheckWork:
                    stateValues.creditAchievedForCheckWork,
                parts: stateValues.scoredDescendants.map(
                    (part: any) =>
                        `${part.componentType}:${part.stateValues.weight}`,
                ),
            });

            const doc =
                stateVariables[await resolvePathToNodeIdx("d")].stateValues;
            const summary: any = {
                document: credits(doc),
                items: doc.componentCreditAchieved,
                itemNumbers: {} as Record<string, number>,
            };
            if (doenetML.includes(`name="outer"`)) {
                summary.outer = credits(
                    stateVariables[await resolvePathToNodeIdx("outer")]
                        .stateValues,
                );
            }
            for (const name of names) {
                summary.itemNumbers[name] =
                    doc.componentNumberByAnswerName[
                        await resolvePathToNodeIdx(name)
                    ];
            }
            return summary;
        }

        for (const { label, doenetML, expected } of cases) {
            it(label, { tags: ["internal"] }, async () => {
                const implicit = await summarize(
                    doenetML.replaceAll(" W>", ">"),
                );
                const explicit = await summarize(
                    doenetML.replaceAll(" W>", ` weight="0">`),
                );

                expect(implicit).eqls(explicit);

                if (expected?.score !== undefined) {
                    expect(implicit.document.creditAchieved).eq(expected.score);
                }
                if (expected?.button !== undefined) {
                    expect(implicit.document.creditAchievedForCheckWork).eq(
                        expected.button,
                    );
                }
                if (expected?.outerButton !== undefined) {
                    expect(implicit.outer.creditAchievedForCheckWork).eq(
                        expected.outerButton,
                    );
                }
                if (expected?.items !== undefined) {
                    expect(implicit.items.length).eq(expected.items);
                }
            });
        }
    });
});
