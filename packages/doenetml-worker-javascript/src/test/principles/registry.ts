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
 * The tag statements of `docs/tags/*.md` (`### point.coordinates:
 * statement`) are entries too, so a test or a case may name them as it names
 * a principle: `principle("point.coordinates")`. A tag statement has no tier.
 */

export type PrincipleTier = 1 | 2 | 3;

/** A principle id, `FAMILY-t.n`: `"VALUES-1.2"`, or a tag statement's id,
 * `tag.slug`: `"point.coordinates"`. */
export type PrincipleId =
    `${string}-${1 | 2}.${number}` | `${string}.${string}`;

export type PrincipleEntry =
    | {
          /** A principle of `docs/principles/`. */
          kind: "principle";
          /** The tier, the `t` of `FAMILY-t.n`. Tier 3 notes have no id. */
          tier: 1 | 2;
          /** The family: `VALUES`. */
          family: string;
          /** The file that states it: `values.md`. */
          doc: string;
          statement: string;
      }
    | {
          /** A tag statement of `docs/tags/`, which has no tier. */
          kind: "tag";
          /** Its tag: `point`. */
          family: string;
          /** The file that states it: `tags/point.md`. */
          doc: string;
          statement: string;
      };

export const principles: Record<string, PrincipleEntry> = Object.fromEntries([
    ...readDocPrinciples().map(({ id, tier, family, doc, statement }) => [
        id,
        { kind: "principle", tier, family, doc, statement },
    ]),
    ...readTagStatements().map(({ id, tag, doc, statement }) => [
        id,
        { kind: "tag", family: tag, doc: `tags/${doc}`, statement },
    ]),
]);

export const otherTags = {
    tier1: "checks a Tier 1 principle, an author guarantee: a new core must pass it before it ships",
    tier2: "checks a Tier 2 principle, a consistency invariant: a new core should hold it",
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
            description:
                entry.kind === "principle"
                    ? `Tier ${entry.tier}: ${entry.statement} (${entry.doc})`
                    : `${entry.statement} (${entry.doc})`,
        });
    }
    for (const [name, description] of Object.entries(otherTags)) {
        tags.push({ name, description });
    }
    return tags;
}
