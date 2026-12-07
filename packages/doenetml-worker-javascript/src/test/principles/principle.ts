import {
    principles,
    type PrincipleEntry,
    type PrincipleId,
    type PrincipleTier,
} from "./registry";

type PartOf<Id extends PrincipleId> = (typeof principles)[Id] extends {
    parts: infer P;
}
    ? keyof P & string
    : never;

/** A principle, or the second-tier part of a split one: `"VAL-7.write"`. */
export type PrincipleRef =
    PrincipleId | { [Id in PrincipleId]: `${Id}.${PartOf<Id>}` }[PrincipleId];

/** The part names of every split principle: `"write"`, `"nesting"`, … */
export type PrincipleRefPart = { [Id in PrincipleId]: PartOf<Id> }[PrincipleId];

/**
 * The tags of a test that checks the given principles, for a test's options:
 *
 * ```ts
 * it("drags a polygon rigidly", { tags: principle("INT-4") }, async () => { … });
 * ```
 *
 * - `principle("INT-4")` is `["INT-4", "tier1"]`.
 * - `principle("VAL-7", "write")` (or `principle("VAL-7.write")`) is
 *   `["VAL-7", "VAL-7.write", "tier2"]`: the second-tier part of a split
 *   principle, counted in that part's tier.
 * - Several principles give every id and the lowest tier number among them:
 *   `principle("INT-4", "VAL-7", "write")` is
 *   `["INT-4", "VAL-7", "VAL-7.write", "tier1"]`.
 *
 * A part name (`"write"`) applies to the id before it. Name only what the test
 * checks, not every id its name mentions in passing.
 *
 * Throws on an id the registry doesn't have, or a part its principle
 * doesn't have, so a typo fails as the test file loads.
 */
export function principle(
    ...refs: [PrincipleRef, ...(PrincipleRef | PrincipleRefPart)[]]
): string[] {
    const registry: Record<string, PrincipleEntry> = principles;
    function has(object: object, key: string) {
        return Object.prototype.hasOwnProperty.call(object, key);
    }

    if (refs.length === 0) {
        throw new Error("principle(): name at least one principle");
    }

    // Each reference as an id and, for a second-tier part, the part's name.
    const checked: { id: string; part?: string }[] = [];
    for (const ref of refs as string[]) {
        const [id, part, ...extra] = ref.split(".");
        if (has(registry, id) && extra.length === 0) {
            checked.push({ id, part });
        } else if (
            checked.length > 0 &&
            checked[checked.length - 1].part === undefined &&
            !ref.includes(".")
        ) {
            // A part name: it applies to the id before it.
            checked[checked.length - 1].part = ref;
        } else {
            throw new Error(
                `principle(): "${ref}" is not a registered principle`,
            );
        }
    }

    const tags: string[] = [];
    let tier: PrincipleTier = 3;
    for (const { id, part } of checked) {
        const entry = registry[id];
        let refTier = entry.tier;
        if (part !== undefined) {
            // Own keys only: `"constructor"` is not a part.
            const partTier =
                entry.parts && has(entry.parts, part)
                    ? entry.parts[part]
                    : undefined;
            if (partTier === undefined) {
                throw new Error(
                    `principle(): ${id} has no part "${part}"${
                        entry.parts
                            ? ` (its parts: ${Object.keys(entry.parts).join(", ")})`
                            : ""
                    }`,
                );
            }
            // The test checks the part, so it counts in the part's tier.
            refTier = partTier;
        }
        for (const tag of part === undefined ? [id] : [id, `${id}.${part}`]) {
            if (!tags.includes(tag)) {
                tags.push(tag);
            }
        }
        tier = Math.min(tier, refTier) as PrincipleTier;
    }

    tags.push(`tier${tier}`);
    return tags;
}
