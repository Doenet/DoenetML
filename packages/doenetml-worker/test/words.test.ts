/**
 * The document's language in the cells worker (#2945): the locale from
 * `initialize`'s `localeData` or the root `<document lang>`, the core's
 * words rendered from `@doenet/i18n`, and the bridge's own words. A few
 * of the JavaScript core's `sectionWordsLocale` cases, in Spanish and
 * German.
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { formatDecimalString, type LocaleData } from "@doenet/i18n";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import {
    NAME,
    NUMBER,
    cellsWords,
    documentLang,
    nestedWords,
} from "../../doenetml-core/src/cells/bridge/words";

vi.hoisted(() => {
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const { CellsCoreWorker } = await import("../src/cells/worker");

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(
            path.resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

const LOCALES = path.resolve(__dirname, "../../i18n/locales");
function localeData(locale: string): LocaleData {
    const resources: Record<string, string> = {};
    for (const tag of [locale, "es", "de"]) {
        const file = path.join(LOCALES, tag, "content.ftl");
        if (fs.existsSync(file))
            resources[tag] = fs.readFileSync(file, "utf-8");
    }
    return { locale, resources };
}

function dast(source: string) {
    return normalizeDocumentDast(lezerToDast(source));
}

/** Every element by its name attribute's component, in a flat DAST. */
async function load(source: string, data?: LocaleData) {
    const worker = new CellsCoreWorker();
    worker.setCoreType("cells");
    await worker.setSource({ source, dast: dast(source) });
    await worker.initialize({ flags: {}, localeData: data });
    return { worker, root: await worker.returnDast() };
}

/** The `value` of each `<text>`, in id order. */
function texts(root: { elements: any[] }): string[] {
    return root.elements
        .filter((e) => e?.name === "text")
        .map((e) => e.data.props.value);
}

/** The labels of the divisions, in id order. */
function labels(root: { elements: any[] }): string[] {
    return root.elements
        .filter((e) => e?.data?.props?.xrefLabel)
        .map((e) => e.data.props.xrefLabel.label);
}

const SECTIONS = `<section name="s"><p>a</p></section>
<example name="ex"><p>c</p></example>
<problem name="pr"><p>d</p></problem>
<text extend="$s.title"/><text extend="$ex.title"/><text extend="$pr.title"/>`;

describe("the words of the document's language", () => {
    it("are only the language in English, and the titles unchanged", async () => {
        const words = cellsWords(dast(SECTIONS), localeData("en"));
        expect(words).toEqual({
            locale: "en",
            core: { locale: "en" },
            bridge: {},
        });
        const { root } = await load(SECTIONS, localeData("en"));
        expect(texts(root)).toEqual(["Section 1", "Example 1", "Problem 2"]);
        expect(labels(root)).toEqual(["Section", "Example", "Problem"]);
    });

    it("group an intComma's digits as JavaScript does (#3005)", async () => {
        const values = ["25236501.35", "-1234.50", "007", "-123456789 m"];
        const source = values
            .map((v) => `<text><intComma>${v}</intComma></text>`)
            .join("");
        const locales = ["en", "en-IN", "es", "hi", "sv", "ar", "pl", "gsw"];
        for (const locale of locales) {
            const { root } = await load(source, { locale, resources: {} });
            const shown = values.map((v) => {
                const number = /^-?\d+(?:\.\d+)?/.exec(v)![0];
                return (
                    formatDecimalString(locale, number) + v.slice(number.length)
                );
            });
            expect(texts(root), locale).toEqual(shown);
        }
    });

    it("follow the host's locale: the titles and the headings", async () => {
        const { root } = await load(SECTIONS, localeData("es"));
        expect(texts(root)).toEqual(["Sección 1", "Ejemplo 1", "Problema 2"]);
        expect(labels(root)).toEqual(["Sección", "Ejemplo", "Problema"]);
    });

    it("follow the root <document lang> over the host's", async () => {
        const source = `<document lang="de">${SECTIONS}</document>`;
        expect(documentLang(dast(source))).toBe("de");
        const { root } = await load(source, localeData("es"));
        const de = cellsWords(dast(source), localeData("es")).core;
        expect(texts(root)).toEqual([
            `${de["section-name.section"]} 1`,
            `${de["section-name.example"]} 1`,
            `${de["section-name.problem"]} 2`,
        ]);
        expect(de["section-name.problem"]).not.toBe("Problem");
    });

    it("are a nested document's own, in its `lang` (#5574)", async () => {
        const source = `<document>${SECTIONS}<document lang="DE"><section name="t"/><graph><point name="P" styleNumber="2"/></graph><text extend="$t.title"/><text extend="$P.styleDescriptionWithNoun"/></document><document lang="en"><section name="u"/><text extend="$u.title"/></document></document>`;
        const { root } = await load(source, localeData("es"));
        expect(texts(root)).toEqual([
            "Sección 1",
            "Ejemplo 1",
            "Problema 2",
            "Abschnitt 2",
            "rotes Quadrat",
            "Section 3",
        ]);
        expect(labels(root)).toEqual([
            "Sección",
            "Ejemplo",
            "Problema",
            "Abschnitt",
            "Section",
        ]);
    });

    it("of a nested language are rendered only where a document writes one", () => {
        const words = (source: string) =>
            nestedWords(dast(source), localeData("es"));
        expect(words(SECTIONS)).toBeUndefined();
        expect(
            words(`<document lang="de"><p>a</p></document>`),
        ).toBeUndefined();
        expect(
            words(`<document><document><p>lang = x</p></document></document>`),
        ).toBeUndefined();
        const nested = words(
            `<document><document lang="de"/><document lang=" DE "/><document lang="en"/></document>`,
        )!;
        expect(Object.keys(nested)).toEqual(["de", "en"]);
        expect(nested.de.core["section-name.section"]).toBe("Abschnitt");
    });

    it("render the core's own words: an answer's labels, a table's and a figure's name", () => {
        const words = cellsWords(dast(SECTIONS), localeData("es"));
        for (const map of [words.core, words.bridge]) {
            expect(map["answer-submit-label"]).toBe("Revisar");
            expect(map["answer-submit-label-no-correctness"]).toBe(
                "Enviar respuesta",
            );
            expect(map["table-name"]).toBe("Tabla");
            expect(map["figure-name"]).toBe("Figura");
        }
    });

    it("render the title template with the core's placeholders", () => {
        const words = cellsWords(dast(SECTIONS), localeData("es")).core;
        expect(words["section-title-prefix[name-number]"]).toBe(
            `${NAME} ${NUMBER}`,
        );
        expect(words["section-title-prefix[number]"]).toBe(NUMBER);
    });

    it("pass an author's renameTo through verbatim", async () => {
        const source = `<problems name="s" renameTo="Lección"><problem/></problems><text extend="$s.title"/>`;
        const { root } = await load(source, localeData("es"));
        expect(texts(root)).toEqual(["Lección 1"]);
    });

    it("translate the bridge's words: a solution's toggle, a proof", async () => {
        const source = `<problem><solution name="sol"><p>x</p></solution></problem><proof><p>y</p></proof>`;
        const { root } = await load(source, localeData("es"));
        const solution = root.elements.find((e: any) => e?.name === "solution");
        const es = cellsWords(dast(source), localeData("es")).bridge;
        expect(solution?.data.props?.sectionName).toBe(es.solution);
        expect(es.solution).not.toBe("Solution");
        expect(labels(root)).toContain(es.proof);
    });

    it("translate a feedback's heading", async () => {
        const source = `<feedback condition="true"><p>x</p></feedback>`;
        // The heading is a chrome message; a host sends every catalog.
        const es: LocaleData = {
            locale: "es",
            resources: {
                es: fs.readFileSync(
                    path.join(LOCALES, "es", "chrome.ftl"),
                    "utf-8",
                ),
            },
        };
        const { root } = await load(source, es);
        const feedback = root.elements.find((e: any) => e?.name === "feedback");
        expect(feedback?.data.props?.heading).toBe("Comentarios");
        const { root: en } = await load(source, localeData("en"));
        const english = en.elements.find((e: any) => e?.name === "feedback");
        expect(english?.data.props?.heading).toBe("Feedback");
    });

    it("leave a word holding a placeholder character out", () => {
        const data: LocaleData = {
            locale: "eo",
            resources: {
                eo: "section-name =\n    .problem = Pro\uE000blemo\n    .section = Sekcio\n",
            },
        };
        const words = cellsWords(dast(SECTIONS), data);
        expect(words.core["section-name.problem"]).toBeUndefined();
        expect(words.core["section-name.section"]).toBe("Sekcio");
    });

    it("call a subsection, at every depth, a section, as the core does", () => {
        const data: LocaleData = {
            locale: "eo",
            resources: { eo: "section-name =\n    .section = Sekcio\n" },
        };
        const { bridge } = cellsWords(dast(SECTIONS), data);
        expect(bridge.subsection).toBe("Sekcio");
        expect(bridge.subsubsection).toBe("Sekcio");
    });
});

describe("the cells worker's size", () => {
    it("takes nothing at run time from @doenet/i18n's index", () => {
        // The index re-exports the locale loaders, whose dynamic imports
        // reach every locale; the cells worker's single-file build inlined
        // them all, 23 MB. The worker's catalogs come from the host
        // (`LocaleData.resources`), so it takes `@doenet/i18n/worker`.
        // Its sources: the worker and its session here, and the document
        // and its bridge in `doenetml-core`.
        const dirs = [
            path.resolve(__dirname, "../../doenetml-core/src/cells"),
            path.resolve(__dirname, "../../doenetml-core/src/cells/bridge"),
            path.resolve(__dirname, "../src/cells"),
        ];
        const offenders = dirs
            .flatMap((dir) =>
                fs
                    .readdirSync(dir)
                    .filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts"))
                    .map((f) => path.join(dir, f)),
            )
            .filter((f) =>
                /^import\s+(?!type\b)[^;]*from\s+"@doenet\/i18n"/m.test(
                    fs.readFileSync(f, "utf-8"),
                ),
            );
        expect(offenders).toEqual([]);
    });
});
