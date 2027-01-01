/**
 * The core API's package depends on the cells core, the parser and i18n
 * alone (Doenet/DoenetML#3163): its source imports nothing else, not another
 * package's source by a relative path, and its `package.json` declares those
 * packages and no others. The worker and the hosts are its consumers, never
 * the other way round. i18n is a dependency by decision: a document's words
 * are rendered in its language, which is part of what it shows.
 *
 * One more, for now: `@doenet/static-assets`'s `component-properties` table,
 * the schema's public properties, which `readProperties` and `writable` read.
 * The cells core's own list of public properties (`components::schema`)
 * does not match the schema's yet (`tests/schema.rs`, `schema-gaps.txt`,
 * #2876); once it does, the table comes from the cells core's build, and
 * this goes.
 *
 * And `@doenet/utils`'s `style/descriptions`, which renders a style's
 * descriptions in the document's language for both cores (INHERITANCE-1.14,
 * #2983): a second copy of its grammar here would drift from it. Not the whole
 * of `style`, whose palettes would be a quarter of the worker.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";

const PACKAGE = path.resolve(__dirname, "..");
const SOURCE = path.join(PACKAGE, "src");

/** The packages the API may import, by name (a subpath is the package's). */
const ALLOWED = ["@doenet/cells-core", "@doenet/parser", "@doenet/i18n"];

/** Imports allowed by their whole specifier alone, as said above. */
const ALLOWED_SUBPATHS = [
    "@doenet/static-assets/component-properties",
    "@doenet/utils/style/descriptions",
];

/** Every source file of the package, tests left out. */
function sourceFiles(dir: string): string[] {
    return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
        const p = path.join(dir, e.name);
        if (e.isDirectory()) return sourceFiles(p);
        return /\.tsx?$/.test(e.name) && !/\.test\.tsx?$/.test(e.name)
            ? [p]
            : [];
    });
}

/** The module specifiers a file imports or re-exports, statically or not. */
function specifiers(file: string): string[] {
    const text = fs.readFileSync(file, "utf8");
    const out: string[] = [];
    for (const m of text.matchAll(
        /(?:\bfrom\s+|\bimport\s*\(\s*|\bimport\s+)["']([^"']+)["']/g,
    )) {
        out.push(m[1]);
    }
    return out;
}

/** The package an import names: `@scope/name` or `name`. */
function packageOf(specifier: string): string {
    const parts = specifier.split("/");
    return specifier.startsWith("@") ? parts.slice(0, 2).join("/") : parts[0];
}

describe("the core API's dependencies", () => {
    const files = sourceFiles(SOURCE);

    it("finds its source", () => {
        expect(files.length).toBeGreaterThan(10);
    });

    it("imports only the cells core, the parser, i18n, the properties table, the style descriptions and itself", () => {
        const outside: string[] = [];
        for (const file of files) {
            for (const spec of specifiers(file)) {
                const where = path.relative(PACKAGE, file);
                if (spec.startsWith(".")) {
                    const target = path.resolve(path.dirname(file), spec);
                    if (!target.startsWith(SOURCE + path.sep)) {
                        outside.push(`${where}: ${spec}`);
                    }
                } else if (
                    !ALLOWED.includes(packageOf(spec)) &&
                    !ALLOWED_SUBPATHS.includes(spec)
                ) {
                    outside.push(`${where}: ${spec}`);
                }
            }
        }
        expect(outside).toEqual([]);
    });

    it("declares exactly those packages", () => {
        const manifest = JSON.parse(
            fs.readFileSync(path.join(PACKAGE, "package.json"), "utf8"),
        );
        expect(Object.keys(manifest.dependencies ?? {}).sort()).toEqual(
            [...ALLOWED, ...ALLOWED_SUBPATHS.map(packageOf)].sort(),
        );
    });
});
