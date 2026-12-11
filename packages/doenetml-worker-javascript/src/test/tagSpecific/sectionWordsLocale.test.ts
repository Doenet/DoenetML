import { describe, expect, it, vi } from "vitest";
import { createTranslator } from "@doenet/i18n";
import { createTestCore } from "../utils/test-core";
import * as ComponentTypes from "../../ComponentTypes";
import {
    composeTitlePrefix,
    sectionNameWord,
    sectionWordsCoverage,
} from "../../utils/sectionWords";

vi.mock("hyperformula");

/**
 * i18n Phase 4 (#1572): the word a sectional block calls itself, the heading
 * it builds around that word, and the two blocks whose default heading is a
 * word of its own — `<hint>` and `<solution>`.
 *
 * Two things are checked throughout, and the second matters as much as the
 * first: that the document's language reaches these definitions at all, and
 * that English comes out character-for-character as it did before, so that
 * every other assertion in this repo stays true of a document that declares no
 * language.
 */
describe("section words follow the document locale @group4", () => {
    async function stateValuesOf(
        doenetML: string,
        names: string[],
        documentLocale?: string,
    ): Promise<Record<string, any>> {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            documentLocale,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const result: Record<string, any> = {};
        for (const name of names) {
            result[name] =
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        return result;
    }

    async function values(
        doenetML: string,
        names: string[],
        variable: string,
        documentLocale?: string,
    ): Promise<Record<string, any>> {
        const all = await stateValuesOf(doenetML, names, documentLocale);
        return Object.fromEntries(
            Object.entries(all).map(([name, sv]) => [name, sv[variable]]),
        );
    }

    describe("the word a block calls itself", () => {
        const doenetML = `
        <section name="s"><p>a</p></section>
        <subsection name="sub"><p>b</p></subsection>
        <example name="ex"><p>c</p></example>
        <problem name="pr"><p>d</p></problem>
        <part name="pa"><p>e</p></part>
        <proof name="pf"><p>f</p></proof>
        `;
        const names = ["s", "sub", "ex", "pr", "pa", "pf"];

        it("renders English by default", { tags: ["internal"] }, async () => {
            expect(await values(doenetML, names, "sectionName")).toEqual({
                s: "Section",
                // A subsection is called a section, at every depth.
                sub: "Section",
                ex: "Example",
                pr: "Problem",
                pa: "Part",
                pf: "Proof",
            });
        });

        it(
            "renders the document's words when it declares a language",
            { tags: ["internal"] },
            async () => {
                expect(
                    await values(doenetML, names, "sectionName", "es"),
                ).toEqual({
                    s: "Sección",
                    sub: "Sección",
                    ex: "Ejemplo",
                    pr: "Problema",
                    pa: "Parte",
                    pf: "Demostración",
                });
            },
        );

        it(
            "passes an author's `renameTo` through verbatim, in every language",
            { tags: ["internal"] },
            async () => {
                // The author named this block themselves. Translating their word
                // would be Doenet overwriting content it did not write.
                // `<section>` and its siblings drop `renameTo`; the plain
                // sectioning components keep it.
                const renamed = `<problems name="s" renameTo="Lección"><p>a</p></problems>`;
                for (const locale of [undefined, "es"]) {
                    expect(
                        (await values(renamed, ["s"], "sectionName", locale)).s,
                    ).eq("Lección");
                }
            },
        );

        it(
            "names every authorable sectional block, with the word it had",
            { tags: ["internal"] },
            async () => {
                // Two failures at once. A new sectional component that nobody adds
                // to the vocabulary would silently keep its JavaScript class name,
                // in every language; and a wrong English word anywhere in the
                // vocabulary would silently change what a document that declares
                // no language renders. Only six of these types are spelled out
                // above, so the rest are pinned here against the class name the
                // word replaced.
                const all = ComponentTypes.allComponentClasses() as Record<
                    string,
                    any
                >;
                const namesItself: [string, string][] = [];
                for (const [componentType, componentClass] of Object.entries(
                    all,
                )) {
                    if (
                        componentType.startsWith("_") ||
                        componentClass.excludeFromSchema
                    ) {
                        continue;
                    }
                    if (
                        componentClass.returnStateVariableDefinitions?.()
                            ?.sectionName !== undefined
                    ) {
                        namesItself.push([componentType, componentClass.name]);
                    }
                }
                const types = namesItself.map(([type]) => type);

                // The scan is the load-bearing half, so check it found something
                // before trusting that it found nothing missing.
                expect(types).toContain("section");
                expect(types).toContain("solution");
                expect(types).toContain("givenAnswer");

                const covered = new Set(sectionWordsCoverage());
                expect(types.filter((type) => !covered.has(type))).toEqual([]);

                // The three element names whose word was never their class name:
                // a subsection at either depth is called a section, and
                // `<givenAnswer>` is called an answer.
                const renamed: Record<string, string> = {
                    subsection: "Section",
                    subsubsection: "Section",
                    givenAnswer: "Answer",
                };
                const t = createTranslator([], {});
                const wrongInEnglish = namesItself
                    .map(([type, className]) => ({
                        type,
                        word: sectionNameWord(t, type, className),
                        expected: renamed[type] ?? className,
                    }))
                    .filter(({ word, expected }) => word !== expected);
                expect(wrongInEnglish).toEqual([]);
            },
        );
    });

    describe("the heading a section builds", () => {
        it("renders English by default", { tags: ["internal"] }, async () => {
            const doenetML = `
            <section name="plain"><p>a</p></section>
            <section name="titled"><title>Limits</title><p>b</p></section>
            <section name="numbered" includeAutoNumber includeAutoName="false">
              <title>Limits</title><p>c</p>
            </section>
            <section name="named" includeAutoName includeAutoNumber="false">
              <title>Limits</title><p>d</p>
            </section>
            <section name="both" includeAutoName includeAutoNumber>
              <title>Limits</title><p>e</p>
            </section>
            <section name="bare" noAutoTitle><p>f</p></section>
            `;
            const names = [
                "plain",
                "titled",
                "numbered",
                "named",
                "both",
                "bare",
            ];
            expect(await values(doenetML, names, "titlePrefix")).toEqual({
                plain: "Section 1",
                // An authored title suppresses both auto pieces unless they
                // were asked for explicitly.
                titled: "",
                // A bare number separates its title with a period, not a colon.
                numbered: "3. ",
                named: "Section: ",
                both: "Section 5: ",
                bare: "",
            });
        });

        it(
            "renders the document's heading when it declares a language",
            { tags: ["internal"] },
            async () => {
                const doenetML = `
            <section name="plain"><p>a</p></section>
            <section name="both" includeAutoName includeAutoNumber>
              <title>Límites</title><p>b</p>
            </section>
            <section name="numbered" includeAutoNumber includeAutoName="false">
              <title>Límites</title><p>c</p>
            </section>
            `;
                const names = ["plain", "both", "numbered"];
                expect(
                    await values(doenetML, names, "titlePrefix", "es"),
                ).toEqual({
                    plain: "Sección 1",
                    both: "Sección 2: ",
                    numbered: "3. ",
                });
            },
        );

        it(
            "renders no number for a section that has none",
            { tags: ["internal"] },
            async () => {
                // `<proof>` is unnumbered. Asked for its number anyway, the
                // concatenation that built this used to render the string "null".
                // It can no longer be asked (`includeAutoNumber` is not an
                // attribute of a `<proof>`, #164), and still renders none.
                const doenetML = `
            <proof name="bare"><p>a</p></proof>
            <proof name="titled"><title>Limits</title><p>b</p></proof>
            `;
                expect(
                    await values(doenetML, ["bare", "titled"], "titlePrefix"),
                ).toEqual({ bare: "Proof", titled: "" });
            },
        );

        it(
            "renders no name for a section renamed to nothing",
            { tags: ["internal"] },
            async () => {
                // `renameTo=""` leaves the block with no word, so the heading is
                // built as though no name had been asked for — without the space
                // and punctuation that would sit around one. The concatenation
                // that built this wrote them anyway: " 1", and a bare ": " where
                // the heading was the name alone.
                const doenetML = `
            <problems name="bare" renameTo="" includeAutoName><p>a</p></problems>
            <problems name="titled" renameTo="" includeAutoName includeAutoNumber="false"><title>Limits</title><p>b</p></problems>
            <problems name="numbered" renameTo="" includeAutoName includeAutoNumber><title>Limits</title><p>c</p></problems>
            `;
                expect(
                    await values(
                        doenetML,
                        ["bare", "titled", "numbered"],
                        "titlePrefix",
                    ),
                ).toEqual({
                    bare: "1",
                    titled: "",
                    // Only the number is left, and it is punctuated the way a
                    // bare number is.
                    numbered: "3. ",
                });
            },
        );

        it(
            "renders no name for a section renamed to blank space",
            { tags: ["internal"] },
            async () => {
                // A name of nothing but blank space shows the reader no word
                // either, and the punctuation around one would read as the same
                // mistake. The name the author wrote still reaches `sectionName`
                // as they wrote it; it is the heading that leaves the piece out.
                //
                // A tab and a non-breaking space are as blank to a reader as a
                // space is, and are what a copy-and-paste tends to leave behind,
                // so all three are read the same way.
                const doenetML = `
            <problems name="bare" renameTo="   " includeAutoName><p>a</p></problems>
            <problems name="titled" renameTo="   " includeAutoName includeAutoNumber="false"><title>Limits</title><p>b</p></problems>
            <problems name="tab" renameTo="\t" includeAutoName><p>c</p></problems>
            <problems name="nbsp" renameTo="\u00a0" includeAutoName><p>d</p></problems>
            `;
                expect(
                    await values(
                        doenetML,
                        ["bare", "titled", "tab", "nbsp"],
                        "titlePrefix",
                    ),
                ).toEqual({ bare: "1", titled: "", tab: "3", nbsp: "4" });
                expect(
                    await values(doenetML, ["bare", "nbsp"], "sectionName"),
                ).toEqual({ bare: "   ", nbsp: "\u00a0" });
            },
        );

        it(
            "numbers a list item by counting its siblings",
            { tags: ["internal"] },
            async () => {
                // A section rendered as a list item takes its number from
                // `countAmongSiblings` rather than from its place among the
                // document's divisions, and hands it to `composeTitlePrefix` as
                // text, the way every section number reaches it.
                const listed = `<problems asList>
              <problems name="a" includeAutoName includeAutoNumber><p>x</p></problems>
              <problems name="b" includeAutoName includeAutoNumber><p>y</p></problems>
            </problems>`;
                const svs = await stateValuesOf(listed, ["b"]);
                expect(svs.b.sectionNumber).eq("2");
                expect(svs.b.titlePrefix).eq("Problems 2");
            },
        );

        it(
            "hands the catalog its number as text",
            { tags: ["internal"] },
            () => {
                // Fluent formats a numeric argument through `Intl`, which would
                // group the thousandth list item as "1,000" in English — and the
                // ten-thousandth as "10.000" in Spanish — reformatting an
                // identifier as though it were a quantity.
                let passed: Record<string, unknown> | undefined;
                composeTitlePrefix({
                    t: (
                        _key: string,
                        args: Record<string, unknown>,
                        english: string,
                    ) => {
                        passed = args;
                        return english;
                    },
                    includeAutoName: true,
                    includeAutoNumber: true,
                    haveTitleChild: false,
                    sectionName: "Problems",
                    sectionNumber: 1000,
                });
                expect(passed?.sectionNumber).eq("1000");
            },
        );

        it("keeps the section number out of the catalog's hands", async () => {
            // `sectionNumber` is built from counters and is an identifier, not
            // a quantity — a deep enumeration must not be reformatted.
            const deep = `
            <section name="a"><subsection name="b" includeParentNumber>
              <p>x</p>
            </subsection></section>
            `;
            expect((await values(deep, ["b"], "sectionNumber", "es")).b).eq(
                "1.1",
            );
        });
    });

    describe("<solution> and <givenAnswer>", () => {
        const doenetML = `
        <problem><solution name="sol"><p>a</p></solution>
        <givenAnswer name="ga"><p>b</p></givenAnswer></problem>
        `;
        const names = ["sol", "ga"];

        it("renders English by default", { tags: ["internal"] }, async () => {
            expect(await values(doenetML, names, "sectionName")).toEqual({
                sol: "Solution",
                ga: "Answer",
            });
        });

        it(
            "renders the document's words when it declares a language",
            { tags: ["internal"] },
            async () => {
                expect(
                    await values(doenetML, names, "sectionName", "es"),
                ).toEqual({
                    sol: "Solución",
                    ga: "Respuesta",
                });
            },
        );
    });

    describe("<hint>", () => {
        it("renders English by default", async () => {
            expect(
                (await values(`<hint name="h"><p>a</p></hint>`, ["h"], "title"))
                    .h,
            ).eq("Hint");
        });

        it("renders the document's word when it declares a language", async () => {
            expect(
                (
                    await values(
                        `<hint name="h"><p>a</p></hint>`,
                        ["h"],
                        "title",
                        "es",
                    )
                ).h,
            ).eq("Pista");
        });

        it("passes an authored title through verbatim, in every language", async () => {
            const authored = `<hint name="h"><title>Try this</title><p>a</p></hint>`;
            for (const locale of [undefined, "es"]) {
                expect((await values(authored, ["h"], "title", locale)).h).eq(
                    "Try this",
                );
            }
        });
    });

    describe("a `<document lang>` written by the author", () => {
        // Everything above reaches the language through the host. `lang` on
        // the document is the author's own route to it, and it is answered by
        // an ancestor lookup that excludes the component it runs on — so a
        // word a `<document>` computes about *itself* needs `ownLocale`.
        // Neither a `<section>` nor a `<hint>` is ever that document, and
        // these pin that the lookup reaches them.

        it(
            "names a section and a hint in the language the root declares",
            { tags: ["internal"] },
            async () => {
                const doenetML = `<document lang="es">
              <section name="s"><p>a</p></section>
              <hint name="h"><p>b</p></hint>
            </document>`;
                const svs = await stateValuesOf(doenetML, ["s", "h"]);
                expect(svs.s.sectionName).eq("Sección");
                expect(svs.s.titlePrefix).eq("Sección 1");
                expect(svs.h.title).eq("Pista");
            },
        );

        it(
            "gives a nested <document> its own language, and its sections with it",
            { tags: ["internal"] },
            async () => {
                // The ancestor lookup finds the *nearest* document, so a section
                // inside the inner one is named in the inner one's language while
                // one outside keeps the outer's.
                const nested = `<document>
              <section name="outer"><p>a</p></section>
              <document name="inner" lang="es">
                <section name="innerSection"><p>b</p></section>
              </document>
            </document>`;
                const svs = await stateValuesOf(nested, [
                    "outer",
                    "innerSection",
                ]);
                expect(svs.outer.sectionName).eq("Section");
                expect(svs.innerSection.sectionName).eq("Sección");
            },
        );
    });
});
