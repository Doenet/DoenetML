/**
 * The order in which an inverse requests its writes, so that when one drag
 * writes one value twice the first write wins (INTERACTION-2.4, #2257).
 *
 * The core keeps the write that lands last. A point at `($x, $x+1)` dragged
 * to (3, 10) writes `x` twice, 3 from its first coordinate and 9 from its
 * second; requesting the second first lets the first land last and win. Each
 * component orders its own inverses this way (INTERACTION-2.4: per component,
 * until the cells core makes a drag's writes one transaction).
 */

/**
 * The array keys of `desiredValues` (`"0"`, `"1"` or `"0,1"`, `"2,0"`), last
 * first: by entry, then by coordinate, each from the highest index down, so
 * that the first coordinate of the first entry is requested last. The order
 * is the same however the keys were inserted, so an inverse that writes to
 * another array, which orders its keys again, keeps it.
 */
export function arrayKeysInFirstWriteOrder(desiredValues) {
    const indices = (key) => String(key).split(",").map(Number);
    return Object.keys(desiredValues).sort((a, b) => {
        const ia = indices(a);
        const ib = indices(b);
        for (let i = 0; i < Math.max(ia.length, ib.length); i++) {
            const diff = (ib[i] ?? 0) - (ia[i] ?? 0);
            if (diff !== 0) {
                return diff;
            }
        }
        return 0;
    });
}

/**
 * `items`, a list of writes (or of what makes them) in the order they read
 * their values, last first, so that the first lands last: two constant codes
 * of a repeat's template that read one `$x`, as `($x, $x+1)` does.
 */
export function inFirstWriteOrder(items) {
    return [...items].reverse();
}
