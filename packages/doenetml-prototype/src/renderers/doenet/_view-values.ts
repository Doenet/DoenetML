/**
 * Reading a view's values defensively. The core types what it sends, but a
 * renderer must not throw when a value is missing or of another kind (a
 * view from an older core, a prop the core left out): it draws nothing for
 * it, or what it draws with no value, rather than an error box in the
 * component's place.
 */

/** `value` if it is text, else undefined. */
export function asText(value: unknown): string | undefined {
    return typeof value === "string" ? value : undefined;
}

/** `value` if it is a list, else an empty one. */
export function asArray<T>(value: T[] | null | undefined | unknown): T[] {
    return Array.isArray(value) ? (value as T[]) : [];
}
