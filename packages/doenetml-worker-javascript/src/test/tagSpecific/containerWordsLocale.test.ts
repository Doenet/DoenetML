import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { getDiagnosticsByType } from "../utils/diagnostics";

vi.mock("hyperformula");

/**
 * i18n Phase 4 (#1572): the words a `<table>`, a `<figure>`, and a
 * `<paginatorControls>` name themselves with.
 *
 * Two things are checked throughout, and the second matters as much as the
 * first: that the document's language reaches these definitions at all, and
 * that English comes out character-for-character as it did before, so that
 * every other assertion in this repo stays true of a document that declares no
 * language.
 */
describe("container words follow the document locale @group4", () => {
    async function values(
        doenetML: string,
        names: string[],
        variable: string,
        documentLocale?: string,
    ): Promise<Record<string, any>> {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            documentLocale,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const result: Record<string, any> = {};
        for (const name of names) {
            const idx = await resolvePathToNodeIdx(name);
            result[name] = stateVariables[idx].stateValues[variable];
        }
        return result;
    }

    describe("<table>", () => {
        const doenetML = `
        <table name="first"><tabular><row><cell>1</cell></row></tabular></table>
        <table name="second"><tabular><row><cell>2</cell></row></tabular></table>
        <table name="unnumbered" number="false"><tabular><row><cell>3</cell></row></tabular></table>
        `;
        const names = ["first", "second", "unnumbered"];

        it("renders English by default", async () => {
            expect(await values(doenetML, names, "tableName")).toEqual({
                first: "Table 1",
                second: "Table 2",
                unnumbered: "Table",
            });
        });

        it("renders the document's words when it declares a language", async () => {
            expect(await values(doenetML, names, "tableName", "es")).toEqual({
                first: "Tabla 1",
                second: "Tabla 2",
                unnumbered: "Tabla",
            });
        });

        it("leaves the enumeration alone, which is the number and not the name", async () => {
            // `$table.tableEnumeration` is what a cross-reference points at.
            // The name around it moved; the identifier did not.
            expect(
                await values(doenetML, ["second"], "tableEnumeration", "es"),
            ).toEqual({ second: "2" });
        });

        // #1582. The separator joining the name to an authored `<title>` was a
        // `": "` in the renderer's JSX, so a Spanish document rendered a
        // Spanish name with English punctuation and no locale could reach it.
        // It is part of the name the worker composes now.
        describe("the separator before an authored title", () => {
            const titled = `
            <table name="t"><title>Results</title><tabular><row><cell>1</cell></row></tabular></table>
            <table name="untitled"><tabular><row><cell>2</cell></row></tabular></table>
            <table name="bare" number="false"><title>Results</title><tabular><row><cell>3</cell></row></tabular></table>
            `;

            it(
                "ends the renderer's prefix with it when a title follows",
                { tags: ["internal"] },
                async () => {
                    expect(
                        await values(titled, ["t", "bare"], "tableNamePrefix"),
                    ).toEqual({ t: "Table 1: ", bare: "Table: " });
                },
            );

            it(
                "leaves the prefix bare when nothing follows",
                { tags: ["internal"] },
                async () => {
                    expect(
                        await values(titled, ["untitled"], "tableNamePrefix"),
                    ).toEqual({ untitled: "Table 2" });
                },
            );

            it(
                "comes from the document's catalog, not from the renderer",
                { tags: ["internal"] },
                async () => {
                    expect(
                        await values(titled, ["t"], "tableNamePrefix", "es"),
                    ).toEqual({ t: "Tabla 1: " });
                },
            );

            it("stays out of the name an author and a cross-reference read", async () => {
                // `$table.tableName` and an `<xref>`'s label want the name
                // alone; punctuation there would show up in both.
                expect(await values(titled, ["t"], "tableName", "es")).toEqual({
                    t: "Tabla 1",
                });
            });
        });
    });

    describe("<figure>", () => {
        const doenetML = `
        <figure name="first"><image source="doenet:a" /></figure>
        <figure name="second"><image source="doenet:b" /></figure>
        <figure name="unnumbered" number="false"><image source="doenet:c" /></figure>
        `;
        const names = ["first", "second", "unnumbered"];

        it("renders English by default", async () => {
            expect(await values(doenetML, names, "figureName")).toEqual({
                first: "Figure 1",
                second: "Figure 2",
                unnumbered: "Figure",
            });
        });

        it("renders the document's words when it declares a language", async () => {
            expect(await values(doenetML, names, "figureName", "es")).toEqual({
                first: "Figura 1",
                second: "Figura 2",
                unnumbered: "Figura",
            });
        });

        // The caption's half of #1582; see `<table>` above.
        describe("the separator before an authored caption", () => {
            const captioned = `
            <figure name="f"><image source="doenet:a" /><caption>A picture</caption></figure>
            <figure name="uncaptioned"><image source="doenet:b" /></figure>
            `;

            it(
                "ends the renderer's prefix with it when a caption follows",
                { tags: ["internal"] },
                async () => {
                    expect(
                        await values(
                            captioned,
                            ["f", "uncaptioned"],
                            "figureNamePrefix",
                        ),
                    ).toEqual({ f: "Figure 1: ", uncaptioned: "Figure 2" });
                },
            );

            it(
                "comes from the document's catalog, not from the renderer",
                { tags: ["internal"] },
                async () => {
                    expect(
                        await values(
                            captioned,
                            ["f"],
                            "figureNamePrefix",
                            "es",
                        ),
                    ).toEqual({ f: "Figura 1: " });
                },
            );

            it("stays out of the name an author and a cross-reference read", async () => {
                expect(
                    await values(captioned, ["f"], "figureName", "es"),
                ).toEqual({ f: "Figura 1" });
            });
        });
    });

    describe("<paginatorControls>", () => {
        const doenetML = `
        <paginatorControls name="pc" paginator="$pgn" />
        <paginator name="pgn">
          <section name="s1"><p>one</p></section>
          <section name="s2"><p>two</p></section>
          <section name="s3"><p>three</p></section>
        </paginator>
        `;
        const names = ["pc"];

        async function labels(documentLocale?: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                documentLocale,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const { stateValues } =
                stateVariables[await resolvePathToNodeIdx("pc")];
            return {
                previousLabel: stateValues.previousLabel,
                nextLabel: stateValues.nextLabel,
                pageLabel: stateValues.pageLabel,
                pageStatus: stateValues.pageStatus,
            };
        }

        it("renders English by default", { tags: ["internal"] }, async () => {
            expect(await labels()).toEqual({
                previousLabel: "Previous",
                nextLabel: "Next",
                pageLabel: "Page",
                pageStatus: "Page 1 of 3",
            });
        });

        it(
            "renders the document's words when it declares a language",
            { tags: ["internal"] },
            async () => {
                expect(await labels("es")).toEqual({
                    previousLabel: "Anterior",
                    nextLabel: "Siguiente",
                    pageLabel: "Página",
                    pageStatus: "Página 1 de 3",
                });
            },
        );

        it("passes authored labels through verbatim, in every language", async () => {
            // The author chose these words for their document. Translating
            // them would be Doenet overwriting content it did not write.
            const authored = `
            <paginatorControls name="pc" paginator="$pgn"
                previousLabel="Atrás" nextLabel="Adelante" pageLabel="Hoja" />
            <paginator name="pgn">
              <section name="s1"><p>one</p></section>
              <section name="s2"><p>two</p></section>
            </paginator>
            `;
            for (const locale of [undefined, "es"]) {
                expect(
                    await values(authored, names, "previousLabel", locale),
                ).toEqual({ pc: "Atrás" });
                expect(
                    await values(authored, names, "nextLabel", locale),
                ).toEqual({ pc: "Adelante" });
            }
        });

        it("passes an authored label through even when it is the English default", async () => {
            // `usedDefault` is what separates "unspecified" from "specified,
            // and happens to match the default" — a plain value comparison
            // would translate this one, against the author's explicit choice.
            const authored = `
            <paginatorControls name="pc" paginator="$pgn" nextLabel="Next" />
            <paginator name="pgn"><section name="s1"><p>one</p></section></paginator>
            `;
            expect(await values(authored, names, "nextLabel", "es")).toEqual({
                pc: "Next",
            });
        });

        it(
            "keeps the whole page status in one language, around the author's own word",
            { tags: ["internal"] },
            async () => {
                // The status is composed in the worker precisely so this holds: an
                // authored `pageLabel` sits inside a sentence in the document's
                // language rather than one in the reader's.
                const authored = `
            <paginatorControls name="pc" paginator="$pgn" pageLabel="Hoja" />
            <paginator name="pgn">
              <section name="s1"><p>one</p></section>
              <section name="s2"><p>two</p></section>
            </paginator>
            `;
                expect(
                    await values(authored, names, "pageStatus", "es"),
                ).toEqual({
                    pc: "Hoja 1 de 2",
                });
            },
        );

        it(
            "keeps the pre-localization value out of an author's reach, an error at load (DIAGNOSTICS-2.1)",
            {
                tags: [
                    ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                    "changed",
                ],
            },
            async () => {
                // The attribute writes to `nextLabelPreLocalize` so the derived
                // definition can tell an unspecified attribute from a specified
                // one. That is plumbing: `$pc.nextLabel` is the label, and the raw
                // value behind it is not a property an author can reference.
                const doc = `
            <paginatorControls name="pc" paginator="$pgn" nextLabel="Onward" />
            <paginator name="pgn"><section name="s1"><p>one</p></section></paginator>
            <text name="label" extend="$pc.nextLabel" />
            <text name="raw" extend="$pc.nextLabelPreLocalize" />
            `;
                // `label` is the control: a `raw` that is not reached says
                // something about reachability only if a reference that should
                // resolve does. A property its source's tag does not have is an
                // error at load, in place of the tag (DIAGNOSTICS-2.7).
                expect(await values(doc, ["label"], "value")).toEqual({
                    label: "Onward",
                });
                const { core } = await createTestCore({ doenetML: doc });
                expect(
                    getDiagnosticsByType(core).errors.map(
                        (e) => `${e.code}: ${e.message}`,
                    ),
                ).eqls([
                    "doenet-e0106: `$pc.nextLabelPreLocalize` names nothing: a `<paginatorControls>` has no property `nextLabelPreLocalize`.",
                ]);
            },
        );
    });

    describe("a `<document lang>` written by the author", () => {
        // Everything above reaches the language through the host. `lang` on
        // the document is the author's own route to it, and it is answered by
        // an ancestor lookup that excludes the component it runs on — so a
        // word a `<document>` computes about *itself* needs `ownLocale`. None
        // of these three is ever a document, and these pin that each reads the
        // language the root declares rather than the host's English.
        const inDocument = (body: string) =>
            `<document lang="es">${body}</document>`;

        it("names a table in the language the root declares", async () => {
            const doenetML = inDocument(
                `<table name="t"><tabular><row><cell>1</cell></row></tabular></table>`,
            );
            expect((await values(doenetML, ["t"], "tableName")).t).eq(
                "Tabla 1",
            );
        });

        it("names a figure in the language the root declares", async () => {
            const doenetML = inDocument(
                `<figure name="f"><image source="doenet:a" /></figure>`,
            );
            expect((await values(doenetML, ["f"], "figureName")).f).eq(
                "Figura 1",
            );
        });

        it(
            "writes the paginator's status in the language the root declares",
            { tags: ["internal"] },
            async () => {
                const doenetML = inDocument(`
            <paginatorControls name="pc" paginator="$pgn" />
            <paginator name="pgn"><section name="s1"><p>one</p></section></paginator>
            `);
                expect((await values(doenetML, ["pc"], "pageStatus")).pc).eq(
                    "Página 1 de 1",
                );
                expect((await values(doenetML, ["pc"], "previousLabel")).pc).eq(
                    "Anterior",
                );
            },
        );
    });
});
