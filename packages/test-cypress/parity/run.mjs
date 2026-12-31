#!/usr/bin/env node
/**
 * The side-by-side parity harness: renders DoenetML documents in the
 * JavaScript viewer and in the prototype viewer (cells core), compares them
 * (DOM, computed styles, pixels) and writes a ranked report. See README.md.
 *
 *   node parity/run.mjs [--sources docs,spec,cypress] [--dir DIR]...
 *       [--sample N] [--seed S] [--jobs J] [--out DIR] [--url URL]
 *       [--only TEXT] [--no-cache] [--diff-images N] [--dist DIR]
 *
 * `--dist DIR` renders a copy of the built host (a snapshot of `dist/`) in
 * place of `dist/`: its cache keys come from that copy, so a long run is
 * not thrown off by a rebuild while it goes.
 */
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { collectCorpus, sampleCorpus, hash } from "./corpus.mjs";
import { openBrowser, renderOne, VIEWERS } from "./render.mjs";
import { compareRenders } from "./compare.mjs";
import { writeReport, coreCrash } from "./report.mjs";

const RANDOM =
    /<(select|sample|shuffle|lorem)|\b(randomizeOrder|shuffleOrder|randomize)\s*(=|\b)/i;
/** A `<cardSort>` or `<matching>` shuffles its cards unless told not to
 * (card_sort.rs: shuffleOrder defaults to true), so it draws at random
 * though it names no random attribute. */
const SHUFFLES_BY_DEFAULT =
    /<(cardSort|matching)\b(?![^>]*\bshuffleOrder\s*=\s*["']?false)/i;
export const isRandom = (doenetML) =>
    RANDOM.test(
        doenetML.replace(
            /\b(shuffleOrder|randomizeOrder)\s*=\s*["']?false["']?/gi,
            "",
        ),
    ) || SHUFFLES_BY_DEFAULT.test(doenetML);

const here = path.dirname(fileURLToPath(import.meta.url));
const PKG = path.resolve(here, "..");

function parseArgs(argv) {
    const o = {
        sources: ["docs", "spec", "cypress"],
        dirs: [],
        sample: 60,
        seed: 1,
        jobs: 4,
        out: path.join(here, "out"),
        url: null,
        only: null,
        cache: true,
        diffImages: 40,
        dist: null,
    };
    for (let i = 0; i < argv.length; i++) {
        const a = argv[i];
        const v = () => argv[++i];
        if (a === "--sources") o.sources = v().split(",").filter(Boolean);
        else if (a === "--dir") o.dirs.push(v());
        else if (a === "--sample") o.sample = Number(v());
        else if (a === "--seed") o.seed = Number(v());
        else if (a === "--jobs") o.jobs = Number(v());
        else if (a === "--out") o.out = path.resolve(v());
        else if (a === "--url") o.url = v();
        else if (a === "--only") o.only = v();
        else if (a === "--no-cache") o.cache = false;
        else if (a === "--diff-images") o.diffImages = Number(v());
        else if (a === "--dist") o.dist = path.resolve(v());
        else if (a === "--help" || a === "-h") {
            console.log(
                fs
                    .readFileSync(fileURLToPath(import.meta.url), "utf8")
                    .split("*/")[0],
            );
            process.exit(0);
        } else throw Error(`unknown argument ${a}`);
    }
    if (o.sources.length === 1 && o.sources[0] === "none") o.sources = [];
    return o;
}

/**
 * What a cached render depends on: the content of every file of the built host
 * that the viewer's page can load, and the harness's own reading of a page.
 * Those files are the page, its core's worker, and whatever the page's scripts
 * and stylesheets name, and so on, so a change to one viewer or its core leaves
 * the other's renders in the cache.
 */
function fingerprints(dist = path.join(PKG, "dist")) {
    const digest = (p) =>
        createHash("sha256").update(fs.readFileSync(p)).digest("hex");
    const assets = new Map(
        fs
            .readdirSync(path.join(dist, "assets"))
            .filter((name) => !name.endsWith(".map"))
            .map((name) => [name, path.join(dist, "assets", name)]),
    );
    const of = (page, workerDir) => {
        const worker = path.join(dist, workerDir);
        const files = new Set([
            path.join(dist, page),
            ...fs
                .readdirSync(worker)
                .filter((name) => !name.endsWith(".map"))
                .map((name) => path.join(worker, name)),
        ]);
        for (const file of files) {
            if (!/\.(html|js|css)$/.test(file) || file.startsWith(worker))
                continue;
            const text = fs.readFileSync(file, "utf8");
            for (const [name] of text.matchAll(/[\w~.-]+\.[a-z0-9]+/g)) {
                if (assets.has(name)) files.add(assets.get(name));
            }
        }
        const entries = [...files].map(
            (p) => `${path.relative(dist, p)} ${digest(p)}`,
        );
        // the harness's own reading of a page is part of every render
        for (const f of ["extract.js", "render.mjs"]) {
            entries.push(`${f} ${digest(path.join(here, f))}`);
        }
        return createHash("sha256")
            .update(entries.sort().join("\n"))
            .digest("hex")
            .slice(0, 12);
    };
    return {
        js: of("legacy.html", "legacy-doenetml-worker"),
        prototype: of("index.html", "doenetml-worker"),
    };
}

/**
 * Warnings when the built host is stale against the cells core: its wasm
 * differs from doenetml-worker's dist-cells or cells-core's pkg, or a Rust
 * source of the core is newer than pkg's wasm. A stale host renders the
 * prototype on an old core, and its differences look like regressions.
 */
export function staleBuildWarnings() {
    const REPO = path.resolve(PKG, "../..");
    const wasm = {
        host: path.join(PKG, "dist/doenetml-worker/cells_wasm_bg.wasm"),
        "doenetml-worker dist-cells": path.join(
            REPO,
            "packages/doenetml-worker/dist-cells/cells_wasm_bg.wasm",
        ),
        "cells-core pkg": path.join(
            REPO,
            "packages/cells-core/pkg/cells_wasm_bg.wasm",
        ),
    };
    const out = [];
    const digest = (p) =>
        fs.existsSync(p)
            ? createHash("sha256").update(fs.readFileSync(p)).digest("hex")
            : null;
    const host = digest(wasm.host);
    for (const [name, p] of Object.entries(wasm)) {
        if (name === "host") continue;
        const d = digest(p);
        if (d && host && d !== host) {
            out.push(
                `the host's cells wasm differs from ${name}'s: rebuild (npm run build -w @doenet/test-cypress)`,
            );
        }
    }
    const pkg = wasm["cells-core pkg"];
    if (fs.existsSync(pkg)) {
        const built = fs.statSync(pkg).mtimeMs;
        let newest = null;
        const walk = (d) => {
            for (const e of fs.readdirSync(d, { withFileTypes: true })) {
                const p = path.join(d, e.name);
                if (e.isDirectory()) {
                    if (e.name !== "target" && !/^tests?$/.test(e.name))
                        walk(p);
                } else if (
                    e.name.endsWith(".rs") &&
                    !/(\.spec|^tests?)\.rs$/.test(e.name)
                ) {
                    const t = fs.statSync(p).mtimeMs;
                    if (t > built && (!newest || t > newest.t)) {
                        newest = { p, t };
                    }
                }
            }
        };
        // only the sources the wasm is built from: not tests, benches or
        // the other crates
        for (const c of ["cells-core", "cells-wasm"]) {
            const src = path.join(REPO, "packages/cells-core/crates", c, "src");
            if (fs.existsSync(src)) walk(src);
        }
        if (newest) {
            out.push(
                `${path.relative(REPO, newest.p)} is newer than cells-core's built wasm: rebuild`,
            );
        }
    }
    return out;
}

async function startPreview(dist) {
    const port = 4400 + Math.floor(Math.random() * 400);
    const child = spawn(
        "npx",
        [
            "vite",
            "preview",
            "--port",
            String(port),
            "--strictPort",
            ...(dist ? ["--outDir", dist] : []),
        ],
        { cwd: PKG, stdio: ["ignore", "pipe", "pipe"], detached: true },
    );
    const url = `http://localhost:${port}/`;
    for (let i = 0; i < 100; i++) {
        await new Promise((r) => setTimeout(r, 300));
        try {
            const r = await fetch(url);
            if (r.ok) return { url, stop: () => process.kill(-child.pid) };
        } catch {}
    }
    process.kill(-child.pid);
    throw Error("vite preview did not start");
}

async function pool(items, jobs, fn) {
    let next = 0;
    await Promise.all(
        Array.from({ length: jobs }, async (_, j) => {
            while (next < items.length) {
                const i = next++;
                await fn(items[i], j, i);
            }
        }),
    );
}

async function main() {
    const opts = parseArgs(process.argv.slice(2));
    if (!fs.existsSync(path.join(PKG, "dist/index.html"))) {
        throw Error(
            "packages/test-cypress/dist is missing: run `npm run build -w @doenet/test-cypress` (or `npm run parity -w @doenet/test-cypress`, which builds first)",
        );
    }
    let docs = sampleCorpus(
        collectCorpus({ sources: opts.sources, dirs: opts.dirs }),
        opts.sample,
        opts.seed,
    );
    if (opts.only) {
        docs = docs.filter(
            (d) => d.key.includes(opts.only) || d.origin.includes(opts.only),
        );
    }
    for (const w of opts.dist ? [] : staleBuildWarnings()) {
        console.warn(`WARNING: stale build: ${w}`);
        if (process.env.GITHUB_ACTIONS) {
            console.log(`::warning title=Parity: stale build::${w}`);
        }
    }
    const fp = fingerprints(opts.dist ?? undefined);
    fs.mkdirSync(opts.out, { recursive: true });
    const cacheDir = path.join(opts.out, "cache");

    const server = opts.url ? null : await startPreview(opts.dist);
    const base = opts.url ?? server.url;
    const { browser, contexts, blocked } = await openBrowser(base, opts.jobs);

    const results = [];
    let done = 0;
    let rendered = 0;
    const t0 = Date.now();
    try {
        await pool(docs, opts.jobs, async (doc, j) => {
            const renders = {};
            for (const viewer of VIEWERS) {
                const dir = path.join(cacheDir, viewer, fp[viewer]);
                const h = hash(doc.doenetML);
                const jsonPath = path.join(dir, `${h}.json`);
                const pngPath = path.join(dir, `${h}.png`);
                if (opts.cache && fs.existsSync(pngPath)) {
                    const r = JSON.parse(fs.readFileSync(jsonPath, "utf8"));
                    r.png = fs.readFileSync(pngPath);
                    renders[viewer] = r;
                    continue;
                }
                const r = await renderOne(contexts[j], base, doc, viewer);
                rendered++;
                fs.mkdirSync(dir, { recursive: true });
                const { png, ...rest } = r;
                fs.writeFileSync(jsonPath, JSON.stringify(rest));
                if (png) fs.writeFileSync(pngPath, png);
                renders[viewer] = r;
            }
            const entry = {
                key: doc.key,
                source: doc.source,
                origin: doc.origin,
                private: !!doc.private,
                // the two cores draw different random numbers for the same
                // variant, so such a document's values differ by design
                random: isRandom(doc.doenetML),
                errors: {
                    js: renders.js.errors ?? [],
                    prototype: renders.prototype.errors ?? [],
                },
            };
            // A viewer that could not load a resource from outside the
            // host (the accessibility script a PreFigure diagram fetches)
            // drew something other than the document: the pair is not
            // comparable, and is listed with the failures. (Not in the lock:
            // its records are of what each viewer draws where it runs.)
            const offline = (r) =>
                doc.source !== "lock" &&
                !r.failed &&
                (r.errors ?? []).some((e) =>
                    /Failed to fetch|Failed to load diagcess script/.test(e),
                )
                    ? "an outside resource did not load (not comparable)"
                    : null;
            // A crash of the cells core is reported as one, with its panic
            // text, before the timeout or error box it leaves behind.
            const failedJs = renders.js.failed ?? offline(renders.js);
            const failedProto =
                coreCrash(renders.prototype.errors) ??
                renders.prototype.failed ??
                offline(renders.prototype);
            if (failedJs || failedProto) {
                entry.failed = {
                    js: failedJs ?? null,
                    prototype: failedProto ?? null,
                };
            } else {
                const c = compareRenders(renders.js, renders.prototype);
                const { diffPng, ...rest } = c;
                Object.assign(entry, rest);
                entry.hasDiffImage = !!diffPng;
                if (diffPng) {
                    const d = path.join(opts.out, "diffs");
                    fs.mkdirSync(d, { recursive: true });
                    fs.writeFileSync(path.join(d, `${doc.key}.png`), diffPng());
                    if (!doc.private) {
                        fs.writeFileSync(
                            path.join(d, `${doc.key}.js.png`),
                            renders.js.png,
                        );
                        fs.writeFileSync(
                            path.join(d, `${doc.key}.prototype.png`),
                            renders.prototype.png,
                        );
                    }
                }
            }
            results.push(entry);
            done++;
            if (done % 10 === 0 || done === docs.length) {
                const s = ((Date.now() - t0) / 1000).toFixed(0);
                process.stdout.write(
                    `  ${done}/${docs.length} documents (${rendered} renders, ${s}s)\n`,
                );
            }
        });
    } finally {
        await browser.close();
        server?.stop();
    }
    results.sort((a, b) => (a.key < b.key ? -1 : 1));
    fs.writeFileSync(
        path.join(opts.out, "results.json"),
        JSON.stringify(results, null, 1),
    );
    const summary = writeReport(results, opts.out, {
        blocked: [...blocked],
        seconds: Math.round((Date.now() - t0) / 1000),
        sample: opts.sample,
        sources: opts.sources,
        dirs: opts.dirs.length,
    });
    console.log(summary);
}

// run only as a script, so `staleBuildWarnings` can be imported
if (
    process.argv[1] &&
    fileURLToPath(import.meta.url) === path.resolve(process.argv[1])
) {
    main().catch((e) => {
        console.error(e);
        process.exit(1);
    });
}
