/**
 * The documents the renderer audits draw (`*.audit.tsx`): every case of the
 * spec corpus (`docs/principles`, `docs/tags`), every DoenetML example of
 * the docs site (`packages/docs-nextra/content`), and every schema tag,
 * alone.
 */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { relative, resolve } from "node:path";
import YAML from "yaml";

export const repo = resolve(__dirname, "../../..");

export type Case = { where: string; source: string };

/** Every `yaml case` of the spec with its DoenetML. */
export function specCases(): Case[] {
    const out: Case[] = [];
    for (const dir of ["docs/principles", "docs/tags"]) {
        for (const file of readdirSync(resolve(repo, dir))) {
            if (!file.endsWith(".md")) continue;
            const text = readFileSync(resolve(repo, dir, file), "utf8");
            for (const m of text.matchAll(/^```yaml case\n([\s\S]*?)^```/gm)) {
                let parsed: any;
                try {
                    parsed = YAML.parse(m[1]);
                } catch {
                    continue;
                }
                if (typeof parsed?.doenetML === "string") {
                    out.push({
                        where: `${dir}/${file}: ${parsed.name}`,
                        source: parsed.doenetML,
                    });
                }
            }
        }
    }
    return out;
}

/** Every `.mdx` file under `dir`. */
function mdxFiles(dir: string): string[] {
    const out: string[] = [];
    for (const entry of readdirSync(dir)) {
        const path = resolve(dir, entry);
        if (statSync(path).isDirectory()) {
            out.push(...mdxFiles(path));
        } else if (entry.endsWith(".mdx")) {
            out.push(path);
        }
    }
    return out;
}

/** Every DoenetML example of the docs site: a fence whose language starts
 * with `doenet` (`doenet-example`, `doenet-editor-horiz`, …). */
export function docsExamples(): Case[] {
    const out: Case[] = [];
    const content = resolve(repo, "packages/docs-nextra/content");
    for (const file of mdxFiles(content)) {
        const text = readFileSync(file, "utf8");
        for (const m of text.matchAll(/^```doenet[^\n]*\n([\s\S]*?)^```/gm)) {
            const line = text.slice(0, m.index).split("\n").length;
            out.push({
                where: `${relative(repo, file)}:${line}`,
                source: m[1],
            });
        }
    }
    return out;
}

type SchemaElement = {
    name: string;
    attributes?: { name: string }[];
    children?: string[];
};

/** The schema's elements. */
export function schemaElements(): SchemaElement[] {
    return JSON.parse(
        readFileSync(
            resolve(
                repo,
                "packages/static-assets/src/generated/doenet-schema.json",
            ),
            "utf8",
        ),
    ).elements;
}

/** Every tag of the schema, alone. */
export function everyTag(): Case[] {
    return schemaElements().map(({ name }) => ({
        where: `<${name}/>`,
        source: `<${name}/>`,
    }));
}

/** The odd values the fuzz pass writes into each attribute in turn. */
export const ODD_VALUES = ["", "-1", "1e308", "NaN", "$nothing", "1 2 3"];

/**
 * Every schema tag with each of its attributes (but `name`) set to each of
 * `ODD_VALUES` in turn: inside a `<graph>` for a tag a graph holds, alone
 * otherwise.
 */
export function fuzzCases(): Case[] {
    const elements = schemaElements();
    const inGraph = new Set(
        elements.find((e) => e.name === "graph")?.children ?? [],
    );
    const out: Case[] = [];
    for (const { name, attributes = [] } of elements) {
        for (const { name: attribute } of attributes) {
            if (attribute === "name") continue;
            for (const value of ODD_VALUES) {
                const tag = `<${name} ${attribute}="${value}"/>`;
                out.push({
                    where: tag,
                    source:
                        inGraph.has(name) && name !== "graph"
                            ? `<graph>${tag}</graph>`
                            : tag,
                });
            }
        }
    }
    return out;
}
