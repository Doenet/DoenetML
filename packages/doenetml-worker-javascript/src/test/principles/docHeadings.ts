import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Reads the principles out of `docs/principles/*.md`, so that
 * `registry.test.ts` can hold `registry.ts` to them.
 *
 * A principle is stated in one of two forms:
 * - a heading, `### VAL-7: statement (Tier 1 to read, Tier 2 to write)`;
 *   the two family headings `### SEL: …` and `### TYPE: …` are principles
 *   too, with the family as their id;
 * - a bold bullet that opens with its id, `- **SEL-1: statement (Tier 2).**`,
 *   used where a family lists its rules inside one section (`SEL-1`–`SEL-8`,
 *   `TYPE-1`–`TYPE-5`, `COMP-12`–`COMP-15`), or with its id and a short name,
 *   `- **REF-3a, alternative pairs (Tier 2).**`, for a rule inside a
 *   principle's section; its bold may run over several lines.
 *
 * Any other heading (`### Decided`, `### 2.2 Tagging …`) is not a principle,
 * and neither is a `D…` decision.
 */

/** The families of principle ids, the part of an id before the hyphen. */
export const principleFamilies = [
    "ACT",
    "ANS",
    "COLL",
    "COMP",
    "CPY",
    "CTX",
    "DIAG",
    "EDIT",
    "INT",
    "NAME",
    "REF",
    "SAVE",
    "SEL",
    "TYPE",
    "VAL",
    "VAR",
] as const;

export type DocPrinciple = {
    id: string;
    /** The statement, without the tier parentheticals. */
    statement: string;
    /**
     * The tiers the heading names, in the order it names them, without
     * repeats: `[1, 2]` for "Tier 1 to read, Tier 2 to write", `[]` for a
     * heading that names none (`INT-6`, and `SAVE-5`'s "not a guarantee").
     */
    tiers: number[];
    /** The file under `docs/principles/` that states it. */
    doc: string;
    line: number;
};

const idPattern = `(?:${principleFamilies.join("|")})(?:-\\d+[a-z]?)?`;
const headingRegex = new RegExp(`^### (${idPattern}): (.*)$`);
const bulletRegex = new RegExp(`^\\s*- \\*\\*(${idPattern})[:,] (.*)$`);

/** The repository's `docs/principles/` directory. */
export const principlesDocsDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../../../../docs/principles",
);

/**
 * Splits the text after `ID: ` into the statement and the tiers. The tiers
 * are read from every parenthetical that names a tier, and from a trailing
 * parenthetical, which holds the heading's metadata (`(not a guarantee)`,
 * `(Tier 1; D41)`); all of these are removed from the statement.
 */
export function splitStatement(text: string): {
    statement: string;
    tiers: number[];
} {
    // A bullet's bold ends with `**`, sometimes after `.`, `,` or `:`.
    let rest = text.replace(/\*\*.*$/, "").trim();
    rest = rest.replace(/[.,:]$/, "").trim();

    const tiers: number[] = [];
    const parentheticals = [...rest.matchAll(/\(([^()]*)\)/g)];
    for (const match of parentheticals) {
        for (const tierMatch of match[1].matchAll(/\bTier (\d)\b/g)) {
            const tier = Number(tierMatch[1]);
            if (!tiers.includes(tier)) {
                tiers.push(tier);
            }
        }
    }

    let statement = rest;
    const last = parentheticals[parentheticals.length - 1];
    if (last && last.index! + last[0].length === rest.length) {
        statement = statement.slice(0, last.index);
    }
    statement = statement
        .replace(/\s*\([^()]*\bTier \d\b[^()]*\)/g, "")
        .replace(/\s+/g, " ")
        .trim();

    return { statement, tiers };
}

/** Every principle stated in `docs/principles/*.md`, in file order. */
export function readDocPrinciples(dir = principlesDocsDir): DocPrinciple[] {
    const result: DocPrinciple[] = [];
    const files = readdirSync(dir)
        .filter((file) => file.endsWith(".md"))
        .sort();
    for (const doc of files) {
        const lines = readFileSync(path.join(dir, doc), "utf8").split("\n");
        for (let i = 0; i < lines.length; i++) {
            const heading = headingRegex.exec(lines[i]);
            if (heading) {
                result.push({
                    id: heading[1],
                    ...splitStatement(heading[2]),
                    doc,
                    line: i + 1,
                });
                continue;
            }
            const bullet = bulletRegex.exec(lines[i]);
            if (bullet) {
                // The bold may continue onto the following lines.
                let text = bullet[2];
                let j = i;
                while (!text.includes("**") && j + 1 < lines.length) {
                    j++;
                    text += " " + lines[j].trim();
                }
                result.push({
                    id: bullet[1],
                    ...splitStatement(text),
                    doc,
                    line: i + 1,
                });
            }
        }
    }
    return result;
}
