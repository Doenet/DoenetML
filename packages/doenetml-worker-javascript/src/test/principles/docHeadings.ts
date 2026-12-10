import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Reads the principles out of `docs/principles/*.md`. They are the one
 * source: `registry.ts` is built from what this reads.
 *
 * A principle is a heading `### FAMILY-t.n: statement`, where `t` is its
 * tier (1 or 2) and `n` numbers the principles of that family and tier from
 * 1. A Tier 3 note has no id and no heading of this form. Any other heading
 * (`### Decided`, `### 2.2 Tagging …`) is not a principle, and neither is a
 * heading inside a fenced code block (the README's template).
 */

/** The families, the part of an id before the hyphen. */
export const principleFamilies = [
    "NAMES",
    "REFERENCES",
    "COPIES",
    "PLACEMENT",
    "LISTS",
    "REPEATS",
    "CHOICES",
    "ATTRIBUTES",
    "PROPERTIES",
    "VALUES",
    "TYPES",
    "INHERITANCE",
    "INTERACTION",
    "SAVING",
    "ACTIONS",
    "ANSWERS",
    "DIAGNOSTICS",
    "EDITOR",
] as const;

export type DocPrinciple = {
    id: string;
    family: string;
    tier: 1 | 2;
    /** Its number within its family and tier. */
    number: number;
    /** The heading's text after `ID: `. */
    statement: string;
    /** The file under `docs/principles/` that states it. */
    doc: string;
    line: number;
};

export const headingRegex = /^### ([A-Z]+)-([12])\.(\d+): (.+)$/;

/**
 * A heading that starts like an id, `### WORD-…`. Every such heading must
 * match `headingRegex`, so that a misspelled id isn't silently skipped.
 */
export const idLikeHeadingRegex = /^### [A-Z]+-/;

/** The repository's `docs/principles/` directory. */
export const principlesDocsDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../../../../docs/principles",
);

/**
 * The lines of each `docs/principles/*.md`, sorted by file name, with the
 * lines inside fenced code blocks blanked.
 */
function docLines(dir: string): { doc: string; lines: string[] }[] {
    return readdirSync(dir)
        .filter((file) => file.endsWith(".md"))
        .sort()
        .map((doc) => {
            let fenced = false;
            const lines = readFileSync(path.join(dir, doc), "utf8")
                .split("\n")
                .map((line) => {
                    if (/^\s*```/.test(line)) {
                        fenced = !fenced;
                        return "";
                    }
                    return fenced ? "" : line;
                });
            return { doc, lines };
        });
}

/** Every principle stated in `docs/principles/*.md`, in file order. */
export function readDocPrinciples(dir = principlesDocsDir): DocPrinciple[] {
    const result: DocPrinciple[] = [];
    for (const { doc, lines } of docLines(dir)) {
        for (let i = 0; i < lines.length; i++) {
            const heading = headingRegex.exec(lines[i]);
            if (heading) {
                const [, family, tier, number, statement] = heading;
                result.push({
                    id: `${family}-${tier}.${number}`,
                    family,
                    tier: Number(tier) as 1 | 2,
                    number: Number(number),
                    statement: statement.trim(),
                    doc,
                    line: i + 1,
                });
            }
        }
    }
    return result;
}

/** The headings that look like an id but aren't one, as `file:line: text`. */
export function malformedIdHeadings(dir = principlesDocsDir): string[] {
    const result: string[] = [];
    for (const { doc, lines } of docLines(dir)) {
        lines.forEach((line, i) => {
            if (idLikeHeadingRegex.test(line) && !headingRegex.test(line)) {
                result.push(`${doc}:${i + 1}: ${line}`);
            }
        });
    }
    return result;
}
