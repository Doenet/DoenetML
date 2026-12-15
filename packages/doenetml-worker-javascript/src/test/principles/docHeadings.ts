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
 * A tag statement is a heading `### tag.slug: statement` in
 * `docs/tags/<tag>.md`, where `tag` is the tag as an author writes it
 * (`point`, `lineSegment`) and the file's name, and `slug` says what the
 * statement is about, in lowercase words joined by hyphens:
 * `### point.coordinates: …`. A tag statement has no tier. A `##` heading
 * groups statements and carries no id. `docs/tags/README.md` and the files
 * in subdirectories (`docs/tags/screening/`) state none.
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

/** A tag statement's heading, `### tag.slug: statement`: the tag starts
 * with a lowercase letter, and the slug is lowercase words and digits
 * joined by hyphens. */
export const tagHeadingRegex =
    /^### ([a-z][A-Za-z0-9]*)\.([a-z0-9]+(?:-[a-z0-9]+)*): (.+)$/;

/**
 * A heading that starts like an id, `### WORD-…`. Every such heading must
 * match `headingRegex`, so that a misspelled id isn't silently skipped.
 */
export const idLikeHeadingRegex = /^### [A-Z]+-/;

/**
 * A heading that starts like a tag statement's id, `### word.…`, or like
 * the numbered ids tag statements had before (`### point-2.9`), which are
 * no longer ids. Every such heading in a tag spec must match
 * `tagHeadingRegex`.
 */
export const tagIdLikeHeadingRegex = /^### [a-z][A-Za-z0-9]*[-.]/;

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
 * The opening of a fenced code block, as CommonMark reads one: three or more
 * backticks or tildes, then the info string, which after backticks holds
 * none (so ```` ```doenet ```` in a paragraph is inline code, not a fence).
 * Null when `line` opens none.
 */
export function fenceOpening(
    line: string,
): { marker: string; info: string } | null {
    const match = /^\s*(`{3,}|~{3,})(.*)$/.exec(line);
    if (!match) return null;
    const [, marker, rest] = match;
    if (marker[0] === "`" && rest.includes("`")) return null;
    return { marker, info: rest.trim() };
}

/** Whether `line` closes the fenced block `marker` opened: the same
 * character, at least as many of it, and nothing after. */
export function closesFence(line: string, marker: string): boolean {
    const match = /^\s*(`{3,}|~{3,})\s*$/.exec(line);
    return (
        match !== null &&
        match[1][0] === marker[0] &&
        match[1].length >= marker.length
    );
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
            // The marker of the fenced block the line is in, if any.
            let fence: string | undefined;
            const lines = readFileSync(path.join(dir, doc), "utf8")
                .split("\n")
                .map((line) => {
                    if (fence === undefined) {
                        fence = fenceOpening(line)?.marker;
                        return fence === undefined ? line : "";
                    }
                    if (closesFence(line, fence)) fence = undefined;
                    return "";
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
    /** `point.coordinates`. */
    id: string;
    /** The tag, as an author writes it: `point`. */
    tag: string;
    /** What the statement is about: `coordinates`. */
    slug: string;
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
                const [, tag, slug, statement] = heading;
                result.push({
                    id: `${tag}.${slug}`,
                    tag,
                    slug,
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
