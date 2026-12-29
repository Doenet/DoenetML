/**
 * The cells core's view's JSON as the viewer is sent it. JSON has no
 * infinite number, so the view sends a prop's as a tagged value, and it is
 * read back as the number here: in the core API's document (its tree and
 * its changes) and in a reference shown apart from it.
 */

/** The key the core's view sends a prop's infinite number under, as JSON
 * has none: `{"$nonFinite": "-Infinity"}` (`NON_FINITE` in the view). */
const NON_FINITE = "$nonFinite";

/** The core's view's JSON (its tree, or its changes), each infinite
 * number it tagged read back as the number. Only a text that holds the tag
 * is read with a reviver. */
export function parseView(json: string): unknown {
    if (!json.includes(`"${NON_FINITE}"`)) return JSON.parse(json);
    return JSON.parse(json, reviveNonFinite);
}

/** A `JSON.parse` reviver: a tagged infinite number (`NON_FINITE`) as the
 * number. */
export function reviveNonFinite(_key: string, value: unknown): unknown {
    if (
        typeof value === "object" &&
        value !== null &&
        !Array.isArray(value) &&
        Object.keys(value).length === 1
    ) {
        const tagged = (value as Record<string, unknown>)[NON_FINITE];
        if (tagged === "Infinity") return Infinity;
        if (tagged === "-Infinity") return -Infinity;
    }
    return value;
}
