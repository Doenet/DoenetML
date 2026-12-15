import { principles, type PrincipleId, type PrincipleTier } from "./registry";

/**
 * The tags of a test that checks the given principles, for a test's options:
 *
 * ```ts
 * it("drags a polygon rigidly", { tags: principle("INTERACTION-1.4") }, async () => { … });
 * ```
 *
 * - `principle("INTERACTION-1.4")` is `["INTERACTION-1.4", "tier1"]`.
 * - Several principles give every id and the lowest tier among them:
 *   `principle("ATTRIBUTES-2.2", "INTERACTION-1.4")` is
 *   `["ATTRIBUTES-2.2", "INTERACTION-1.4", "tier1"]`.
 *
 * A tag statement of `docs/tags/` is named the same way:
 * `principle("point-1.2")`.
 *
 * Name only what the test checks, not every id its name mentions in passing.
 * A test of a Tier 3 note, which has no id, is tagged `"tier3"` alone.
 *
 * Throws on an id the docs don't have, so a typo fails as the test file
 * loads.
 */
export function principle(...ids: [PrincipleId, ...PrincipleId[]]): string[] {
    if (ids.length === 0) {
        throw new Error("principle(): name at least one principle");
    }
    const tags: string[] = [];
    let tier: PrincipleTier = 3;
    for (const id of ids) {
        if (!Object.prototype.hasOwnProperty.call(principles, id)) {
            throw new Error(
                `principle(): "${id}" is not a principle in docs/principles or a tag statement in docs/tags`,
            );
        }
        if (!tags.includes(id)) {
            tags.push(id);
        }
        tier = Math.min(tier, principles[id].tier) as PrincipleTier;
    }
    tags.push(`tier${tier}`);
    return tags;
}
