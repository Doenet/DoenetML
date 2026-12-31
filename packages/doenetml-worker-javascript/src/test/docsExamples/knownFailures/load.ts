/**
 * The known-failure lists of the docs examples are directories of one JSON
 * file per docs page (`cells/reference/point.json`), each an object keyed by
 * `exampleKey`. One file per page keeps two changes to different pages out
 * of each other's lines, so they merge without conflicts.
 */
import fs from "node:fs";
import path from "node:path";

/** Every entry of the JSON files under `dir`, by key; none when the
 * directory is missing. */
export function loadPages<T>(dir: string): Record<string, T> {
    const out: Record<string, T> = {};
    if (!fs.existsSync(dir)) return out;
    const walk = (d: string) => {
        for (const e of fs.readdirSync(d, { withFileTypes: true })) {
            const p = path.join(d, e.name);
            if (e.isDirectory()) walk(p);
            else if (e.name.endsWith(".json")) {
                Object.assign(out, JSON.parse(fs.readFileSync(p, "utf8")));
            }
        }
    };
    walk(dir);
    return out;
}

/** The page file an `exampleKey` belongs in, under a list's directory:
 * the example's file, without `.mdx` (`reference/point.mdx#…` →
 * `reference/point.json`). */
export function pageFile(dir: string, key: string): string {
    return path.join(dir, key.split("#")[0].replace(/\.mdx?$/, "") + ".json");
}

/** Write `list` as one file per page under `dir`, its entries sorted by
 * key, replacing what the directory held. */
export function writePages(dir: string, list: Record<string, unknown>) {
    fs.rmSync(dir, { recursive: true, force: true });
    const pages = new Map<string, [string, unknown][]>();
    for (const [key, entry] of Object.entries(list)) {
        const file = pageFile(dir, key);
        if (!pages.has(file)) pages.set(file, []);
        pages.get(file)!.push([key, entry]);
    }
    for (const [file, entries] of pages) {
        fs.mkdirSync(path.dirname(file), { recursive: true });
        entries.sort(([a], [b]) => (a < b ? -1 : 1));
        fs.writeFileSync(
            file,
            JSON.stringify(Object.fromEntries(entries), null, 4) + "\n",
        );
    }
}
