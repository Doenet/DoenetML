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
import type { LocaleData } from "@doenet/i18n";
import { initCellsCore } from "./loadCellsCore";
import { NAME, NUMBER, cellsWords, documentLang } from "./words";

vi.hoisted(() => {
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const { CellsCoreWorker } = await import("./worker");

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(
            path.resolve(
                __dirname,
                "../../../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        ),
    );
});

const LOCALES = path.resolve(__dirname, "../../../i18n/locales");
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
    it("are empty in English, and the titles unchanged", async () => {
        const words = cellsWords(dast(SECTIONS), localeData("en"));
        expect(words).toEqual({ locale: "en", core: {}, bridge: {} });
        const { root } = await load(SECTIONS, localeData("en"));
        expect(texts(root)).toEqual(["Section 1", "Example 2", "Problem 3"]);
        expect(labels(root)).toEqual(["Section", "Example", "Problem"]);
    });

    it("follow the host's locale: the titles and the headings", async () => {
        const { root } = await load(SECTIONS, localeData("es"));
        expect(texts(root)).toEqual(["Sección 1", "Ejemplo 2", "Problema 3"]);
        expect(labels(root)).toEqual(["Sección", "Ejemplo", "Problema"]);
    });

    it("follow the root <document lang> over the host's", async () => {
        const source = `<document lang="de">${SECTIONS}</document>`;
        expect(documentLang(dast(source))).toBe("de");
        const { root } = await load(source, localeData("es"));
        const de = cellsWords(dast(source), localeData("es")).core;
        expect(texts(root)).toEqual([
            `${de["section-name.section"]} 1`,
            `${de["section-name.example"]} 2`,
            `${de["section-name.problem"]} 3`,
        ]);
        expect(de["section-name.problem"]).not.toBe("Problem");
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
        const dir = __dirname;
        const offenders = fs
            .readdirSync(dir)
            .filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts"))
            .filter((f) =>
                /^import\s+(?!type\b)[^;]*from\s+"@doenet\/i18n"/m.test(
                    fs.readFileSync(path.join(dir, f), "utf-8"),
                ),
            );
        expect(offenders).toEqual([]);
    });
});

describe("the cells worker's size", () => {
    it("takes nothing at run time from @doenet/i18n's index", () => {
        // The index re-exports the locale loaders, whose dynamic imports
        // reach every locale; the cells worker's single-file build inlined
        // them all, 23 MB. The worker's catalogs come from the host
        // (`LocaleData.resources`), so it takes `@doenet/i18n/worker`.
        const dir = __dirname;
        const offenders = fs
            .readdirSync(dir)
            .filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts"))
            .filter((f) =>
                /^import\s+(?!type\b)[^;]*from\s+"@doenet\/i18n"/m.test(
                    fs.readFileSync(path.join(dir, f), "utf-8"),
                ),
            );
        expect(offenders).toEqual([]);
    });
});
