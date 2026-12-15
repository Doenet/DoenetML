import { readDocPrinciples, readTagStatements } from "./docHeadings";

/**
 * The principles of `docs/principles/*.md`, one entry per id, and the Vitest
 * tags they register (`docs/principles/testing-principles.md` §2).
 *
 * The entries are read from the docs' headings, `### FAMILY-t.n: statement`,
 * so the docs are the one source: a principle added, renamed or re-tiered
 * there is a tag here, and a test naming an id the docs no longer have
 * throws as its file loads.
 *
 * The tag statements of `docs/tags/*.md` (`### point-1.2: statement`) are
 * entries too, so a test or a case may name them as it names a principle:
 * `principle("point-1.2")`.
 */

export type PrincipleTier = 1 | 2 | 3;

/** A principle id, `FAMILY-t.n`: `"VALUES-1.2"`, or a tag statement's id,
 * `tag-t.n`: `"point-1.2"`. */
export type PrincipleId = `${string}-${1 | 2}.${number}`;

export type PrincipleEntry = {
    /** The tier, the `t` of `FAMILY-t.n`. Tier 3 notes have no id. */
    tier: 1 | 2;
    /** The family (`VALUES`), or for a tag statement its tag (`point`). */
    family: string;
    /** A principle of `docs/principles/`, or a tag statement of
     * `docs/tags/`. */
    kind: "principle" | "tag";
    /** The file that states it: `values.md`, `tags/point.md`. */
    doc: string;
    statement: string;
};

export const principles: Record<string, PrincipleEntry> = Object.fromEntries([
    ...readDocPrinciples().map(({ id, tier, family, doc, statement }) => [
        id,
        { tier, family, kind: "principle", doc, statement },
    ]),
    ...readTagStatements().map(({ id, tier, tag, doc, statement }) => [
        id,
        { tier, family: tag, kind: "tag", doc: `tags/${doc}`, statement },
    ]),
]);

export const otherTags = {
    tier1: "checks a Tier 1 principle or tag statement, an author guarantee: a new core must pass it before it ships",
    tier2: "checks a Tier 2 principle or tag statement, a consistency invariant: a new core should hold it",
    tier3: "pins incidental behavior (Tier 3): a rewrite may change it",
    internal:
        "depends on the JavaScript core's private state (core.core, componentInfoObjects, state variables that are not public properties, an entry's children, the name resolver) or calls or spies on its modules directly, so another core need not pass it",
    rendering: "checks what is rendered, not a principle",
    math: "checks math or feature correctness, not a principle",
    changed:
        "checks behavior that was deliberately changed from what the JavaScript core did before: an older core fails it by design",
} as const;

/** Every tag a test may carry, as Vitest's `test.tags` registers them. */
export function principleTagDefinitions(): {
    name: string;
    description: string;
}[] {
    const tags: { name: string; description: string }[] = [];
    for (const [id, entry] of Object.entries(principles)) {
        tags.push({
            name: id,
            description: `Tier ${entry.tier}: ${entry.statement} (${entry.doc})`,
        });
    }
    for (const [name, description] of Object.entries(otherTags)) {
        tags.push({ name, description });
    }
    return tags;
}
