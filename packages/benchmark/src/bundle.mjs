// Bundle size per core: everything a page fetches to render a document,
// raw and brotli (quality 11, what a CDN serves precompressed). Reads the
// built dists; build them first:
//   npm run build -w packages/standalone
//   npm run build:rust-viewer      (the new viewer's page, after building
//                                   packages/doenetml)
//   npm run build:legacy-viewer    (the JS core's viewer, after building
//                                   packages/doenetml-legacy)
//   BENCH_MACHINE=<id> node src/bundle.mjs   (the run's bundle.json)
// A set whose dist is not built is skipped with a warning.
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { brotliCompressSync } from "node:zlib";
import { packageRoot, repoRoot } from "./fixtures.mjs";
import { appendRecord, openRun } from "./results.mjs";

const standalone = resolve(repoRoot, "packages/standalone/dist");
const rustViewer = resolve(packageRoot, "browser/rust-viewer/dist");
const coreWorker = resolve(repoRoot, "packages/doenetml-worker/dist");
const cellsWorker = resolve(repoRoot, "packages/doenetml-worker/dist-cells");
const legacyViewer = resolve(packageRoot, "browser/legacy-viewer/dist");

/** Files matched under a dist root; a `*` matches one hashed segment. */
function files(root, patterns) {
    if (!existsSync(root)) return [];
    const all = readdirSync(root, { recursive: true }).filter((f) =>
        statSync(resolve(root, f)).isFile(),
    );
    return patterns.flatMap((p) => {
        const re = new RegExp(
            "^" +
                p
                    .replace(/[.+?^${}()|[\]\\]/g, "\\$&")
                    .replace(/\*/g, "[^/]*") +
                "$",
        );
        return all.filter((f) => re.test(f)).map((f) => resolve(root, f));
    });
}

/**
 * What the prototype's page loads before a document renders: the files its
 * built `index.html` names (the entry script, the chunks it preloads, the
 * stylesheet), served under `/rust/`. The chunks it imports on demand (the
 * code editor, the PreTeXt renderers) are left out, as the JS core's
 * renderer chunks are.
 */
function eagerPage(root) {
    const html = resolve(root, "index.html");
    if (!existsSync(html)) return [];
    const named = [
        ...readFileSync(html, "utf8").matchAll(
            /(?:src|href)="\/rust\/([^"]+)"/g,
        ),
    ].map(([, path]) => resolve(root, path));
    return [html, ...named];
}

/**
 * The ES module `entry` under `root` and every chunk it imports statically,
 * transitively: what a page that loads it fetches before it runs. The
 * chunks it imports on demand (`import(...)`) are left out.
 */
function eagerModules(root, entry) {
    const seen = new Set();
    const visit = (file) => {
        const path = resolve(root, file);
        if (seen.has(path) || !existsSync(path)) return;
        seen.add(path);
        const source = readFileSync(path, "utf8");
        // `import ... from "./x.js"` and `import "./x.js"`, minified or not;
        // never `import("./x.js")`.
        for (const [, dep] of source.matchAll(
            /(?:^|[;\n}])\s*import\s*(?:[^"'()]*?from\s*)?["']\.\/([^"']+\.js)["']/g,
        )) {
            visit(join(dirname(file), dep));
        }
    };
    visit(entry);
    return [...seen];
}

/**
 * The sets. The JS core's eager set is what its embed (browser/legacy-viewer)
 * loads before a document renders: the script and what it imports statically,
 * the stylesheet, the worker and the Rust wasm the worker fetches for DAST
 * normalization. Renderer chunks loaded on demand are left out; the whole dist
 * (without source maps) is given for context. The Rust core is that wasm
 * alone. The cells core is the new viewer's page (browser/rust-viewer, its
 * eager files) with the worker it loads.
 */
const SETS = {
    // [dist roots the set reads, the files]
    "javascript (eager set)": () => [
        [legacyViewer],
        [
            ...eagerModules(legacyViewer, "doenet-standalone.js"),
            ...files(legacyViewer, [
                "style.css",
                "doenetml-worker/index.js",
                "doenetml-worker/lib_doenetml_worker_bg.wasm",
            ]),
        ],
    ],
    "javascript (whole dist, no maps)": () => [
        [legacyViewer],
        files(legacyViewer, ["*", "*/*", "*/*/*"]).filter(
            (f) => !f.endsWith(".map"),
        ),
    ],
    "rust (wasm only)": () => [
        [coreWorker],
        files(coreWorker, ["lib_doenetml_worker_bg.wasm"]),
    ],
    // `@doenet/standalone` as an embed loads it: the script, the chunk it
    // loads and what that imports statically (not the editor's chunks, nor
    // the others it loads on demand), its stylesheet and the cells worker it
    // starts.
    "cells (prototype standalone)": () => [
        [standalone],
        [
            ...files(standalone, ["doenet-standalone.js"]),
            // Read only where it is built: CI's viewer-perf job skips this set.
            ...files(standalone, ["doenet-standalone.js"]).flatMap((facade) =>
                eagerModules(
                    standalone,
                    readFileSync(facade, "utf8").match(
                        /["'`]\.\/(chunks\/index-[^"'`]+\.js)["'`]/,
                    )[1],
                ),
            ),
            ...files(standalone, [
                "style.css",
                "doenetml-worker/index.js",
                "doenetml-worker/cells_wasm_bg.wasm",
            ]),
        ],
    ],
    "cells (prototype viewer page)": () => [
        [rustViewer, cellsWorker],
        [
            ...eagerPage(rustViewer),
            ...files(cellsWorker, ["cells-worker.js", "cells_wasm_bg.wasm"]),
        ],
    ],
};
const cache = new Map();
function measure(file) {
    if (!cache.has(file)) {
        const b = readFileSync(file);
        cache.set(file, {
            file: file.replace(repoRoot + "/", ""),
            raw: b.length,
            brotli: brotliCompressSync(b).length,
        });
    }
    return cache.get(file);
}
function mb(x) {
    return (x / 1e6).toFixed(2).padStart(6);
}
const records = [];
for (const [set, list] of Object.entries(SETS)) {
    const [roots, setFiles] = list();
    const missing = roots.filter((r) => !existsSync(r));
    if (missing.length) {
        console.warn(`${set}: skipped, not built: ${missing.join(", ")}`);
        continue;
    }
    const rows = setFiles.map(measure);
    const raw = rows.reduce((a, r) => a + r.raw, 0);
    const brotli = rows.reduce((a, r) => a + r.brotli, 0);
    console.log(`${set}: ${mb(raw)} MB raw, ${mb(brotli)} MB brotli`);
    if (rows.length <= 8)
        for (const r of rows)
            console.log(`    ${mb(r.raw)}  ${mb(r.brotli)}  ${r.file}`);
    // The sum alone: the files are named by content hash, so a list of
    // them means nothing once the dist is rebuilt.
    records.push({ set, raw_bytes: raw, brotli_bytes: brotli });
}
const run = openRun({
    machine: process.env.BENCH_MACHINE,
    cores: [],
    layer: "bundle",
    sets: records.map((r) => r.set),
});
for (const r of records) appendRecord(run.records, r);
console.log(`wrote ${run.records}`);
