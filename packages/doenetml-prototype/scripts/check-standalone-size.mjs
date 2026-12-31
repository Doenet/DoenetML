/**
 * Guards what the standalone bundle (`dist-standalone/`, `build:standalone`)
 * makes a page fetch before it draws, so a later import can't silently undo
 * the loading work of packages/benchmark/METHOD.md's TTI section:
 *
 *  - **Budgets** (`standalone-size-budgets.json`): the eager JavaScript,
 *    `doenet-standalone.js` and every chunk it imports statically, raw and
 *    at brotli quality 11 (what a host serves), and `style.css`.
 *  - **What stays out**: no module the prototype loads with a dynamic
 *    `import()` (in `src/` and `standalone/`) may be in the eager chunks,
 *    as their source maps list them, or the import splits nothing. A
 *    relative target is matched by its file; a package's by its marker in
 *    the budgets file. A target this can't place fails, so a rename can't
 *    quietly switch the check off.
 *  - **The cells worker's directory**: the worker and its wasm in
 *    `doenetml-worker/<hash>/`, which the eager chunk names, so a host can
 *    serve them `immutable`.
 *  - **The text's font**: `style.css` declares every face of Open Sans the
 *    editor package's `fonts.css` does, and each font file it names is there.
 *
 *   npm run check:size -w packages/doenetml-prototype
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const PACKAGE_ROOT = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "..",
);
const BUDGETS_FILE = path.join(PACKAGE_ROOT, "standalone-size-budgets.json");
const DIST = path.join(PACKAGE_ROOT, "dist-standalone");
const FONTS_FILE = path.join(
    PACKAGE_ROOT,
    "../doenetml-editor/src/styles/fonts.css",
);
const ENTRY = "doenet-standalone.js";

const kb = (bytes) => `${(bytes / 1000).toFixed(1)} kB`;
const brotli = (buffer) =>
    zlib.brotliCompressSync(buffer, {
        params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
    }).length;

/** `doenet-standalone.js` and the chunks it imports statically. */
export function eagerChunks(dist) {
    const seen = new Set();
    const queue = [ENTRY];
    while (queue.length) {
        const file = queue.pop();
        if (seen.has(file)) continue;
        seen.add(file);
        const text = fs.readFileSync(path.join(dist, file), "utf8");
        for (const m of text.matchAll(
            /(?:\bfrom|\bimport)\s*["']\.\/([^"']+\.js)["']/g,
        )) {
            queue.push(m[1]);
        }
    }
    return [...seen];
}

/** The `@font-face` rules of `css`: each one's family, weight and style, and
 * the files it names, without those inlined. */
export function fontFaces(css) {
    return [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map(([, body]) => {
        const value = (name) =>
            body
                .match(new RegExp(`(?:^|[;\\s])${name}\\s*:\\s*([^;]+)`))?.[1]
                .trim()
                .replace(/["']/g, "") ?? "normal";
        const weight = value("font-weight");
        return {
            family: value("font-family"),
            // A minifier writes `normal` and `bold` as numbers.
            weight: { normal: "400", bold: "700" }[weight] ?? weight,
            style: value("font-style"),
            files: [...body.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/g)]
                .map((m) => m[1])
                .filter((url) => !url.startsWith("data:")),
        };
    });
}

/** What is wrong with the fonts of the stylesheet `css`, whose files are
 * beside it (`exists`), given the faces it should have. */
export function fontProblems(css, wanted, exists) {
    const problems = [];
    const name = (f) => `${f.family} ${f.weight} ${f.style}`;
    const faces = fontFaces(css);
    const declared = new Set(faces.map(name));
    for (const face of wanted) {
        if (!declared.has(name(face)))
            problems.push(
                `style.css has no @font-face for ${name(face)}, so text in it is drawn in a fallback font`,
            );
    }
    for (const face of faces) {
        for (const file of face.files) {
            if (!exists(file))
                problems.push(
                    `style.css loads ${name(face)} from ${file}, which is not beside it`,
                );
        }
    }
    return problems;
}

/** The source files of `chunks`, by their source maps, absolute. */
function eagerSources(dist, chunks) {
    const sources = new Set();
    for (const chunk of chunks) {
        const map = path.join(dist, `${chunk}.map`);
        if (!fs.existsSync(map)) continue;
        for (const source of JSON.parse(fs.readFileSync(map, "utf8")).sources) {
            sources.add(path.resolve(dist, source));
        }
    }
    return sources;
}

function sourceFiles(dir) {
    return fs
        .readdirSync(dir, { recursive: true })
        .map(String)
        .filter((name) => /\.tsx?$/.test(name) && !/\.test\./.test(name))
        .map((name) => path.join(dir, name));
}

/** Every dynamic `import("…")` of the prototype's own code. */
export function dynamicImports(root) {
    const imports = [];
    for (const dir of ["src", "standalone"]) {
        for (const file of sourceFiles(path.join(root, dir))) {
            const text = fs.readFileSync(file, "utf8");
            for (const m of text.matchAll(/import\(\s*"([^"<>]+)"\s*\)/g)) {
                imports.push({ from: file, target: m[1] });
            }
        }
    }
    return imports;
}

function resolveRelative(from, target) {
    const base = path.resolve(path.dirname(from), target);
    for (const candidate of [
        base,
        `${base}.ts`,
        `${base}.tsx`,
        path.join(base, "index.ts"),
        path.join(base, "index.tsx"),
    ]) {
        if (fs.existsSync(candidate) && fs.statSync(candidate).isFile())
            return candidate;
    }
    return null;
}

function main() {
    const budgets = JSON.parse(fs.readFileSync(BUDGETS_FILE, "utf8"));
    const problems = [];
    const lines = [];
    if (!fs.existsSync(path.join(DIST, ENTRY))) {
        console.error(
            `✗ dist-standalone/${ENTRY} is missing: build it first (npm run build:standalone -w packages/doenetml-prototype)`,
        );
        process.exit(1);
    }

    // Budgets.
    const chunks = eagerChunks(DIST);
    const measured = {
        "eager JavaScript": chunks.map((chunk) =>
            fs.readFileSync(path.join(DIST, chunk)),
        ),
        "style.css": [fs.readFileSync(path.join(DIST, "style.css"))],
    };
    for (const [what, budget] of Object.entries(budgets.budgets)) {
        const buffers = measured[what];
        if (!buffers) {
            problems.push(`budget "${what}" measures nothing this check knows`);
            continue;
        }
        const raw = buffers.reduce((sum, b) => sum + b.length, 0);
        const br = buffers.reduce((sum, b) => sum + brotli(b), 0);
        for (const [kind, size, max] of [
            ["raw", raw, budget.maxBytes],
            ["brotli", br, budget.maxBrotliBytes],
        ]) {
            lines.push(
                `  ${what} (${kind}): ${kb(size)} of ${kb(max)} (${((size / max) * 100).toFixed(1)}%)`,
            );
            if (!(size <= max))
                problems.push(
                    `${what} (${kind}) is ${kb(size)}, over its ${kb(max)} ceiling. ` +
                        `Load what grew it lazily, or, if the growth is intended, raise the ceiling ` +
                        `and the observation in packages/doenetml-prototype/standalone-size-budgets.json in the same commit.`,
                );
        }
    }
    lines.push(`  eager chunks: ${chunks.join(", ")}`);

    // What stays out.
    const sources = eagerSources(DIST, chunks);
    const allowed = new Set(
        Object.keys(budgets.eagerDynamicImports).map((file) =>
            path.join(PACKAGE_ROOT, file),
        ),
    );
    let lazy = 0;
    for (const { from, target } of dynamicImports(PACKAGE_ROOT)) {
        const where = path.relative(PACKAGE_ROOT, from);
        if (target.startsWith(".")) {
            const file = resolveRelative(from, target);
            if (!file) {
                problems.push(
                    `${where}: import("${target}") names no file this check finds`,
                );
            } else if (sources.has(file) && !allowed.has(file)) {
                problems.push(
                    `${path.relative(PACKAGE_ROOT, file)} is loaded with import() from ${where}, but is in the eager chunk: ` +
                        `something imports it statically and uses it, which undoes the split`,
                );
            } else lazy++;
            continue;
        }
        const marker = budgets.packageMarkers[target];
        if (!marker) {
            problems.push(
                `${where}: import("${target}") has no marker in standalone-size-budgets.json's packageMarkers: ` +
                    `add the path fragment its sources have in a source map`,
            );
        } else if ([...sources].some((source) => source.includes(marker))) {
            problems.push(
                `${target} is loaded with import() from ${where}, but its sources (${marker}) are in the eager chunk`,
            );
        } else lazy++;
    }
    lines.push(`  modules loaded with import() kept out of them: ${lazy}`);

    // The cells worker's directory.
    const workerDir = path.join(DIST, "doenetml-worker");
    const hashed = fs.existsSync(workerDir)
        ? fs
              .readdirSync(workerDir)
              .filter((name) => /^[A-Za-z0-9_-]{8}$/.test(name))
        : [];
    if (hashed.length !== 1) {
        problems.push(
            `doenetml-worker/ should hold one hashed directory with the cells worker, not ${hashed.length}`,
        );
    } else {
        const dir = hashed[0];
        for (const file of ["cells-worker.js", "cells_wasm_bg.wasm"]) {
            if (!fs.existsSync(path.join(workerDir, dir, file)))
                problems.push(`doenetml-worker/${dir}/${file} is missing`);
        }
        const named = chunks.some((chunk) =>
            fs
                .readFileSync(path.join(DIST, chunk), "utf8")
                .includes(`${dir}/cells-worker.js`),
        );
        if (!named)
            problems.push(
                `the eager chunk does not start the worker from doenetml-worker/${dir}/`,
            );
        lines.push(`  cells worker: doenetml-worker/${dir}/`);
    }

    // The text's font.
    const wanted = fontFaces(fs.readFileSync(FONTS_FILE, "utf8"));
    if (wanted.length === 0) problems.push(`${FONTS_FILE} declares no font`);
    problems.push(
        ...fontProblems(
            fs.readFileSync(path.join(DIST, "style.css"), "utf8"),
            wanted,
            (file) => fs.existsSync(path.join(DIST, file)),
        ),
    );
    lines.push(`  text fonts: ${wanted.length} faces`);

    console.log(`Standalone bundle:\n${lines.join("\n")}`);
    if (problems.length) {
        console.error(`\n${problems.map((p) => `✗ ${p}`).join("\n")}`);
        process.exit(1);
    }
    console.log(
        "\nThe eager chunks are within budget, and what they should not hold stays out.",
    );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
