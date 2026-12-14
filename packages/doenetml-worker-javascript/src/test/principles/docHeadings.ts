import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Reads the principles out of `docs/principles/*.md`, and the tag
 * statements out of `docs/tags/*.md`. They are the one source:
 * `registry.ts` is built from what this reads.
 *
 * A principle is a heading `### FAMILY-t.n: statement`, where `t` is its
 * tier (1 or 2) and `n` numbers the principles of that family and tier from
 * 1. A Tier 3 note has no id and no heading of this form. Any other heading
 * (`### Decided`, `### 2.2 Tagging …`) is not a principle, and neither is a
 * heading inside a fenced code block (the README's template).
 *
 * A tag statement is a heading `### tag-t.n: statement` in
 * `docs/tags/<tag>.md`, where `tag` is the tag as an author writes it
 * (`point`, `lineSegment`) and the file's name: `### point-1.2: …`. Tier 1
 * states what authors are told, tier 2 an invariant. `docs/tags/README.md`
 * and the files in subdirectories (`docs/tags/screening/`) state none.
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

/** A tag statement's heading: the tag starts with a lowercase letter. */
export const tagHeadingRegex = /^### ([a-z][A-Za-z0-9]*)-([12])\.(\d+): (.+)$/;

/**
 * A heading that starts like an id, `### WORD-…`. Every such heading must
 * match `headingRegex`, so that a misspelled id isn't silently skipped.
 */
export const idLikeHeadingRegex = /^### [A-Z]+-/;

/** A heading that starts like a tag statement's id, `### word-…`. */
export const tagIdLikeHeadingRegex = /^### [a-z][A-Za-z0-9]*-/;

/** The repository's `docs/principles/` directory. */
export const principlesDocsDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../../../../docs/principles",
);

/** The repository's `docs/tags/` directory. */
export const tagsDocsDir = path.resolve(principlesDocsDir, "../tags");

/** The tag specs: `docs/tags/*.md` but the README. */
export function tagSpecFiles(dir = tagsDocsDir): string[] {
    if (!existsSync(dir)) return [];
    return readdirSync(dir)
        .filter((file) => file.endsWith(".md") && file !== "README.md")
        .sort();
}

/**
 * The lines of each `*.md` of `dir` (or of the files given), sorted by file
 * name, with the lines inside fenced code blocks blanked.
 */
function docLines(
    dir: string,
    files?: string[],
): { doc: string; lines: string[] }[] {
    return (files ?? readdirSync(dir))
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

export type TagStatement = {
    /** `point-1.2`. */
    id: string;
    /** The tag, as an author writes it: `point`. */
    tag: string;
    tier: 1 | 2;
    /** Its number within its tag and tier. */
    number: number;
    statement: string;
    /** The file under `docs/tags/` that states it. */
    doc: string;
    line: number;
};

/** Every tag statement in `docs/tags/*.md`, in file order. */
export function readTagStatements(dir = tagsDocsDir): TagStatement[] {
    const result: TagStatement[] = [];
    for (const { doc, lines } of docLines(dir, tagSpecFiles(dir))) {
        for (let i = 0; i < lines.length; i++) {
            const heading = tagHeadingRegex.exec(lines[i]);
            if (heading) {
                const [, tag, tier, number, statement] = heading;
                result.push({
                    id: `${tag}-${tier}.${number}`,
                    tag,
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

/** The headings of `docs/tags/*.md` that look like a statement's id but
 * aren't one, as `file:line: text`. */
export function malformedTagHeadings(dir = tagsDocsDir): string[] {
    const result: string[] = [];
    for (const { doc, lines } of docLines(dir, tagSpecFiles(dir))) {
        lines.forEach((line, i) => {
            if (
                (tagIdLikeHeadingRegex.test(line) ||
                    idLikeHeadingRegex.test(line)) &&
                !tagHeadingRegex.test(line)
            ) {
                result.push(`${doc}:${i + 1}: ${line}`);
            }
        });
    }
    return result;
}
