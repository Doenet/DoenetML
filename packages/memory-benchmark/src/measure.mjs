/**
 * Memory benchmark for embedded DoenetML.
 *
 * Serves the built `@doenet/standalone` bundle locally, loads it in headless
 * Chromium under several embedding scenarios, and reports memory per scenario:
 *
 *   - blank      baseline browser with no DoenetML
 *   - direct-N   N viewers sharing one realm (renderDoenetViewerToContainer)
 *   - iframe-N   N viewers in one iframe each (as @doenet/doenetml-iframe
 *                and PreTeXt embed them)
 *
 * Primary metric (Linux only): PSS summed over the whole browser process
 * tree, read from /proc/<pid>/smaps_rollup. PSS divides shared pages among
 * the processes sharing them, so the total is not inflated by shared
 * memory the way summed RSS would be. On other platforms only the
 * renderer-reported JS heap is available.
 *
 * The baseline numbers in https://github.com/Doenet/DoenetML/issues/1441
 * were produced with this harness.
 *
 * Document-scaling scenarios (`repeat-S`) render one viewer with a generated
 * document containing S `<repeatForSequence>` iterations (~5 components plus
 * strings each), so worker-side costs that grow with component count show up.
 *
 * Usage:
 *   npm run benchmark -w @doenet/memory-benchmark
 *   node src/measure.mjs [--counts 1,4] [--sizes 25,250]
 *                        [--doenetml path/to/doc.doenetml]
 */
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { execSync } from "node:child_process";
import { createRequire } from "node:module";
import { chromium } from "playwright";

const HERE = import.meta.dirname;
const require = createRequire(import.meta.url);
const STANDALONE_DIST = path.resolve(HERE, "../../standalone/dist");
// The prototype viewer's page, for `--core rust` and `--core cells`; it
// loads the core workers from /doenetml-worker/.
const RUST_VIEWER_DIST = path.resolve(
    HERE,
    "../../benchmark/browser/rust-viewer/dist",
);
const PAGES = path.resolve(HERE, "../pages");
// The core worker bundle, served same-origin for the workers-* scenarios so
// they can boot raw workers without going through a viewer.
const WORKER_DIST = path.dirname(
    require.resolve("@doenet/doenetml-worker/index.js"),
);
// The cells core's worker, built apart from the others and served beside
// them at /doenetml-worker/.
const CELLS_WORKER_DIST = path.dirname(
    require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
);
// Comlink (the worker's RPC layer), served to the workers-* page.
const COMLINK_ESM = require.resolve("comlink/dist/esm/comlink.mjs");

/**
 * Bundle the windowed-mounting page (pages-src/windowed.jsx) with esbuild
 * (hoisted at the repo root as a vite dependency) and return its source.
 * Unlike the other scenario pages, this one uses the REAL
 * `@doenet/doenetml-iframe` component — the parking logic under measurement
 * lives in that wrapper, so a hand-rolled mimic would measure the browser,
 * not the feature. Resolves to the package's built `dist/` via its exports
 * map (the wireit dependency builds it first).
 */
async function buildWindowedPageScript() {
    const esbuild = require("esbuild");
    const result = await esbuild.build({
        entryPoints: [path.resolve(HERE, "../pages-src/windowed.jsx")],
        bundle: true,
        write: false,
        format: "esm",
        target: "es2022",
        define: { "process.env.NODE_ENV": '"production"' },
        logLevel: "silent",
    });
    return result.outputFiles[0].text;
}

const DEFAULT_DOENETML = `
<p>What is <m>1+1</m>? <answer name="ans"><mathInput/>2</answer></p>
<graph size="small"><point name="P">(1,2)</point></graph>
<p>Point coords: $P.coords</p>
<section><title>More</title>
  <p><mathInput name="mi" /> squared is <math simplify>$mi^2</math></p>
</section>`;

// Settle times: MathJax typesetting and worker allocation continue after the
// cores report initialized, and we want post-GC steady state, not the peak.
const SETTLE_MS = 10_000;
const POST_GC_MS = 3_000;

/**
 * Generate a document with n repeatForSequence iterations. Each iteration
 * contributes a <p>, a <math>, two <number>s, and a <boolean> (plus strings),
 * so component count scales at roughly 5n. This exercises the document-scaling
 * worker costs tracked in DoenetML issues #1428-#1431.
 */
function makeRepeatDoc(n) {
    return `
<p>Document with ${n} repeat iterations.</p>
<repeatForSequence name="rep" from="1" to="${n}" valueName="i">
  <p>Item <number>$i</number>:
    <math simplify name="m">$i x + $i^2</math>,
    value <number name="v">$i^2 + $i</number>,
    even: <boolean name="e">mod($v,2) = 0</boolean>
  </p>
</repeatForSequence>`;
}

function parseArgs() {
    const args = process.argv.slice(2);
    const opts = {
        counts: [1, 4],
        sizes: [25, 250],
        doenetML: DEFAULT_DOENETML,
        only: null,
        // Which core's viewer the scenarios embed: the JS core through the
        // standalone bundle, or the Rust or the cells core through the
        // prototype viewer.
        core: "javascript",
    };
    for (let i = 0; i < args.length; i++) {
        if (args[i] === "--counts") {
            opts.counts = args[++i].split(",").filter(Boolean).map(Number);
        } else if (args[i] === "--sizes") {
            opts.sizes = args[++i].split(",").filter(Boolean).map(Number);
        } else if (args[i] === "--doenetml") {
            opts.doenetML = fs.readFileSync(args[++i], "utf8");
        } else if (args[i] === "--core") {
            opts.core = args[++i];
            if (!["javascript", "rust", "cells"].includes(opts.core)) {
                console.error(`--core must be javascript, rust or cells`);
                process.exit(1);
            }
        } else if (args[i] === "--only") {
            // Regex over scenario names; non-matching scenarios are skipped.
            opts.only = new RegExp(args[++i]);
        } else {
            console.error(`Unknown argument: ${args[i]}`);
            process.exit(1);
        }
    }
    return opts;
}

/**
 * Serve the standalone dist and the scenario pages on an ephemeral port.
 *
 * `cors: true` adds `Access-Control-Allow-Origin: *` so this server can stand in
 * for the jsdelivr CDN in the cross-origin scenario (jsdelivr serves package
 * files with CORS). A second instance with `cors` set serves `/standalone/*` to
 * an iframe whose realm origin is the *main* server — modelling how PreTeXt and
 * doenet.org load `@doenet/standalone` cross-origin from a CDN.
 */
function startServer(docs, { cors = false, json = {}, extra = {} } = {}) {
    const MIME = {
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".css": "text/css",
        ".html": "text/html",
        ".map": "application/json",
        ".json": "application/json",
        ".wasm": "application/wasm",
    };
    const server = http.createServer((req, res) => {
        const url = new URL(req.url, "http://localhost");
        const corsHeaders = cors ? { "access-control-allow-origin": "*" } : {};
        if (url.pathname in json) {
            res.writeHead(200, {
                "content-type": "application/json",
                ...corsHeaders,
            });
            res.end(JSON.stringify(json[url.pathname]));
            return;
        }
        if (url.pathname in extra) {
            // In-memory generated assets (e.g. the esbuild-built windowed
            // page script).
            const { content, type } = extra[url.pathname];
            res.writeHead(200, { "content-type": type, ...corsHeaders });
            res.end(content);
            return;
        }
        if (url.pathname === "/doenetml-source") {
            // Scenario pages fetch their document source from here; ?doc=
            // selects among the default and generated repeat documents.
            const doc = url.searchParams.get("doc") ?? "default";
            if (!(doc in docs)) {
                res.writeHead(404);
                res.end("unknown doc: " + doc);
                return;
            }
            res.writeHead(200, {
                "content-type": "text/plain",
                ...corsHeaders,
            });
            res.end(docs[doc]);
            return;
        }
        let root, rel;
        if (url.pathname.startsWith("/standalone/")) {
            root = STANDALONE_DIST;
            rel = url.pathname.slice("/standalone/".length);
        } else if (url.pathname.startsWith("/worker/")) {
            root = WORKER_DIST;
            rel = url.pathname.slice("/worker/".length);
        } else if (url.pathname.startsWith("/doenetml-worker/")) {
            // Where the prototype's page loads the core workers from.
            rel = url.pathname.slice("/doenetml-worker/".length);
            root = fs.existsSync(path.join(CELLS_WORKER_DIST, rel))
                ? CELLS_WORKER_DIST
                : WORKER_DIST;
        } else if (url.pathname.startsWith("/rust/")) {
            root = RUST_VIEWER_DIST;
            rel = url.pathname.slice("/rust/".length) || "index.html";
        } else if (url.pathname === "/comlink.mjs") {
            root = path.dirname(COMLINK_ESM);
            rel = path.basename(COMLINK_ESM);
        } else {
            root = PAGES;
            rel = url.pathname.replace(/^\//, "");
        }
        const filePath = path.join(root, rel);
        if (
            !filePath.startsWith(root) ||
            !fs.existsSync(filePath) ||
            fs.statSync(filePath).isDirectory()
        ) {
            res.writeHead(404);
            res.end("not found: " + url.pathname);
            return;
        }
        res.writeHead(200, {
            "content-type":
                MIME[path.extname(filePath)] ?? "application/octet-stream",
            "cache-control": "no-store",
            ...corsHeaders,
        });
        fs.createReadStream(filePath).pipe(res);
    });
    return new Promise((resolve) => {
        server.listen(0, "127.0.0.1", () => {
            resolve({ server, port: server.address().port });
        });
    });
}

/** All pids in the process tree rooted at the given pids. */
function descendants(rootPids) {
    const out = execSync("ps -eo pid=,ppid=").toString().trim().split("\n");
    const children = new Map();
    for (const line of out) {
        const [pid, ppid] = line.trim().split(/\s+/).map(Number);
        if (!children.has(ppid)) children.set(ppid, []);
        children.get(ppid).push(pid);
    }
    const seen = new Set(rootPids);
    const queue = [...rootPids];
    while (queue.length) {
        const p = queue.shift();
        for (const c of children.get(p) ?? []) {
            if (!seen.has(c)) {
                seen.add(c);
                queue.push(c);
            }
        }
    }
    return [...seen];
}

/** Find browser processes by the unique user-data-dir in their cmdline. */
function findPidsByMarker(marker) {
    const pids = [];
    for (const entry of fs.readdirSync("/proc")) {
        if (!/^\d+$/.test(entry)) continue;
        try {
            const cmdline = fs.readFileSync(`/proc/${entry}/cmdline`, "utf8");
            if (cmdline.includes(marker)) pids.push(Number(entry));
        } catch {
            // process exited between listing and reading
        }
    }
    return pids;
}

function pssByProcessType(pids) {
    const byType = {};
    let total = 0;
    for (const pid of pids) {
        try {
            const rollup = fs.readFileSync(`/proc/${pid}/smaps_rollup`, "utf8");
            const mb =
                parseInt(rollup.match(/^Pss:\s+(\d+) kB/m)?.[1] ?? "0", 10) /
                1024;
            let type = "browser";
            try {
                const cmdline = fs
                    .readFileSync(`/proc/${pid}/cmdline`, "utf8")
                    .replaceAll("\0", " ");
                // e.g. --type=renderer or --type=gpu-process (note the hyphen)
                const m = cmdline.match(/--type=([\w-]+)/);
                if (m) type = m[1];
            } catch {
                // cmdline unreadable; leave type as "browser"
            }
            byType[type] = (byType[type] ?? 0) + mb;
            total += mb;
        } catch {
            // process exited or not readable
        }
    }
    for (const k of Object.keys(byType)) byType[k] = Math.round(byType[k]);
    return { totalPssMB: Math.round(total), byType };
}

/**
 * `BENCH_NPM_MIRROR=<dir>`, as packages/benchmark's browser harness reads
 * it: requests to jsDelivr's npm CDN (`https://cdn.jsdelivr.net/npm/<package>@<version>/<file>`,
 * MathJax and its font) are answered from `<dir>/<package>@<version>/<file>`,
 * each package's npm tarball unpacked there, for a machine whose network
 * does not reach the CDN. Without it there, the viewers would run without
 * MathJax and measure less than a reader's browser holds. A file the
 * mirror lacks fails as the CDN would.
 */
const NPM_MIRROR = process.env.BENCH_NPM_MIRROR;
const MIRROR_TYPES = {
    js: "text/javascript",
    json: "application/json",
    css: "text/css",
    woff: "font/woff",
    woff2: "font/woff2",
};
async function mirrorNpm(context) {
    if (!NPM_MIRROR) return;
    const root = path.resolve(NPM_MIRROR);
    await context.route("https://cdn.jsdelivr.net/npm/**", (route) => {
        const rel = new URL(route.request().url()).pathname.slice(
            "/npm/".length,
        );
        const file = path.resolve(root, decodeURIComponent(rel));
        if (!file.startsWith(root) || !fs.existsSync(file)) {
            return route.fulfill({ status: 404 });
        }
        return route.fulfill({
            body: fs.readFileSync(file),
            contentType:
                MIRROR_TYPES[file.split(".").pop() ?? ""] ??
                "application/octet-stream",
        });
    });
}

async function runScenario({ name, url, expectInitialized }, idx) {
    const userDataDir = path.join(
        os.tmpdir(),
        `doenet-membench-${process.pid}-${idx}`,
    );
    fs.rmSync(userDataDir, { recursive: true, force: true });
    const context = await chromium.launchPersistentContext(userDataDir, {
        headless: true,
        args: ["--no-sandbox", "--disable-dev-shm-usage"],
        // The workspace's Playwright may be newer than the browsers on this
        // machine; BENCH_CHROMIUM points it at one that is installed (the
        // same variable packages/benchmark's browser harness reads).
        ...(process.env.BENCH_CHROMIUM
            ? { executablePath: process.env.BENCH_CHROMIUM }
            : {}),
    });
    await mirrorNpm(context);
    try {
        const page = context.pages()[0] ?? (await context.newPage());
        await page.goto(url, { waitUntil: "load", timeout: 60_000 });
        // Each scenario page sets window.__done once its viewers are created
        // and counts cores reporting ready via initializedCallback.
        await page.waitForFunction(() => window.__done === true, null, {
            timeout: 120_000,
        });
        // A page reports a document its core could not load through
        // window.__loadError instead of counting it initialized.
        await page.waitForFunction(
            (expected) =>
                window.__initializedCount >= expected || window.__loadError,
            expectInitialized ?? 0,
            { timeout: 300_000 },
        );
        const loadError = await page.evaluate(() => window.__loadError);
        if (loadError) {
            throw new Error(`document did not load: ${loadError}`);
        }
        await page.waitForTimeout(SETTLE_MS);

        // Force a GC in the main realm so we measure retained, not garbage.
        const client = await context.newCDPSession(page);
        try {
            await client.send("HeapProfiler.enable");
            await client.send("HeapProfiler.collectGarbage");
        } catch {
            // GC is best-effort; ignore if the CDP domain is unavailable
        }
        await page.waitForTimeout(POST_GC_MS);

        const result = {
            name,
            workers: page.workers().length,
            frames: page.frames().length,
            mainRealmJsHeapMB: await page.evaluate(() =>
                performance.memory
                    ? Math.round(performance.memory.usedJSHeapSize / 1048576)
                    : -1,
            ),
        };
        if (process.platform === "linux") {
            const pids = descendants(findPidsByMarker(userDataDir));
            Object.assign(result, pssByProcessType(pids));
        }
        return result;
    } finally {
        await context.close();
        fs.rmSync(userDataDir, { recursive: true, force: true });
    }
}

const opts = parseArgs();

if (
    opts.core === "javascript" &&
    !fs.existsSync(path.join(STANDALONE_DIST, "doenet-standalone.js"))
) {
    console.error(
        `Built standalone bundle not found at ${STANDALONE_DIST}.\n` +
            "Run: npm run build -w @doenet/standalone",
    );
    process.exit(1);
}
if (
    (opts.core === "rust" || opts.core === "cells") &&
    !fs.existsSync(path.join(RUST_VIEWER_DIST, "index.html"))
) {
    console.error(
        `Built prototype viewer page not found at ${RUST_VIEWER_DIST}.\n` +
            "Run: npm run build:rust-viewer -w @doenet/benchmark",
    );
    process.exit(1);
}
if (process.platform !== "linux") {
    console.warn(
        "Not on Linux: /proc-based PSS is unavailable, reporting only " +
            "the main realm's JS heap. Worker/iframe memory will NOT be " +
            "included — run on Linux for the full numbers.",
    );
}

const docs = { default: opts.doenetML };
for (const size of opts.sizes) {
    docs[`repeat-${size}`] = makeRepeatDoc(size);
}

// Normalized DAST of the empty document, for the workers-* scenarios' minimal
// (document-independent) core handshake.
const parser = await import("@doenet/parser");
const emptyDast = parser.normalizeDocumentDast(parser.lezerToDast(""), true);

// The windowed page's script is bundled from @doenet/doenetml-iframe's
// build, which only the JS core's windowed-* scenarios need.
const needWindowed =
    opts.core === "javascript" &&
    (!opts.only ||
        ["windowed-8-3", "windowed-16-3"].some((n) => opts.only.test(n)));
const { server, port } = await startServer(docs, {
    json: { "/empty-dast.json": emptyDast },
    extra: needWindowed
        ? {
              "/windowed.js": {
                  content: await buildWindowedPageScript(),
                  type: "text/javascript",
              },
          }
        : {},
});
const base = `http://127.0.0.1:${port}`;
// Second, CORS-enabled server on a different port = a different origin. It
// stands in for the jsdelivr CDN: the `iframe-xorigin-*` scenarios load
// `@doenet/standalone` from here into an iframe whose realm origin is `base`,
// so the worker (co-located with the bundle) is cross-origin to the realm —
// the situation PreTeXt and doenet.org are actually in.
const { server: cdnServer, port: cdnPort } = await startServer(docs, {
    cors: true,
});
const cdnBase = `http://127.0.0.1:${cdnPort}`;
// The cells and Rust cores' viewers have no embed API, so only the scenarios
// that put each viewer in its own same-origin iframe have an equivalent; the
// rest (one realm, shared workers, raw workers, windowed mounting) are the JS
// core's.
const iframeScenarios = (page) => [
    { name: "blank", url: `${base}/blank.html`, expectInitialized: 0 },
    ...opts.counts.map((n) => ({
        name: `iframe-${n}`,
        url: `${base}/${page}?n=${n}`,
        expectInitialized: n,
    })),
    ...opts.sizes.map((size) => ({
        name: `repeat-${size}`,
        url: `${base}/${page}?n=1&doc=repeat-${size}`,
        expectInitialized: 1,
    })),
];
const javascriptScenarios = [
    { name: "blank", url: `${base}/blank.html`, expectInitialized: 0 },
    ...opts.counts.flatMap((n) => [
        {
            name: `direct-${n}`,
            url: `${base}/direct.html?n=${n}`,
            expectInitialized: n,
        },
        {
            name: `iframe-${n}`,
            url: `${base}/iframes.html?n=${n}`,
            expectInitialized: n,
        },
        {
            // Same as iframe-N, but the bundle (and its co-located worker) is
            // served cross-origin from the CDN server.
            name: `iframe-xorigin-${n}`,
            url: `${base}/iframes.html?n=${n}&cdn=${encodeURIComponent(cdnBase)}`,
            expectInitialized: n,
        },
        {
            // Same as direct-N, but with the shared core-worker host (#1466)
            // opted in: cores multiplex onto shared workers instead of one
            // dedicated worker per viewer.
            name: `shared-${n}`,
            url: `${base}/direct.html?n=${n}&shared=1`,
            expectInitialized: n,
        },
        {
            // The full deployment model (#1466 milestone 3): cross-origin CDN
            // bundle AND the parent-owned shared host worker, so the iframes'
            // cores multiplex onto one worker (as doenetml-iframe's
            // useSharedCoreWorker arranges).
            name: `iframe-shared-${n}`,
            url: `${base}/iframes.html?n=${n}&cdn=${encodeURIComponent(cdnBase)}&shared=1`,
            expectInitialized: n,
        },
    ]),
    // Per-worker fixed floor: N raw core workers, no viewers/documents.
    // `parse` = worker script evaluated only; `init` = + WASM compile and the
    // document-independent JS-core handshake on an empty document (no
    // generateDast). The marginal cost per `init` worker is the per-instance
    // share a multiplexed/shared worker (#1441 stream E) would eliminate.
    ...opts.counts.flatMap((n) => [
        {
            name: `workers-parse-${n}`,
            url: `${base}/workers.html?n=${n}&stage=parse`,
            expectInitialized: n,
        },
        {
            name: `workers-init-${n}`,
            url: `${base}/workers.html?n=${n}&stage=init`,
            expectInitialized: n,
        },
    ]),
    // Windowed mounting (#1441 stream B): N real `@doenet/doenetml-iframe`
    // viewers with mountPolicy {mode:"windowed", maxLiveViewers:3}; the page
    // settles at ~3 live realms with the rest parked (state flushed, iframe
    // replaced by a placeholder). Fixed counts rather than opts.counts: the
    // headline is the marginal cost per additional PARKED instance
    // ((windowed-16-3 − windowed-8-3)/8), which should be ≈ 0 MB.
    ...[8, 16].map((count) => ({
        name: `windowed-${count}-3`,
        url: `${base}/windowed.html?n=${count}&keep=3`,
        expectInitialized: 1,
    })),
    // Document-scaling: one viewer, generated large document.
    ...opts.sizes.map((size) => ({
        name: `repeat-${size}`,
        url: `${base}/direct.html?n=1&doc=repeat-${size}`,
        expectInitialized: 1,
    })),
];
const scenarios = (
    opts.core === "javascript"
        ? javascriptScenarios
        : iframeScenarios(`${opts.core}-iframes.html`).filter(
              // The Rust core has no repeat: it drops the repeat documents'
              // iterations, so their rows would measure an empty document.
              (s) => !(opts.core === "rust" && s.name.startsWith("repeat-")),
          )
).filter((s) => !opts.only || opts.only.test(s.name));

const results = [];
for (let i = 0; i < scenarios.length; i++) {
    const s = scenarios[i];
    process.stderr.write(`Running ${s.name} ...\n`);
    try {
        results.push({ core: opts.core, ...(await runScenario(s, i)) });
    } catch (e) {
        results.push({
            core: opts.core,
            name: s.name,
            error: String(e).slice(0, 300),
        });
    }
}
server.close();
cdnServer.close();

console.log(JSON.stringify(results, null, 2));

// Human-readable summary with per-instance marginal costs.
const byName = Object.fromEntries(results.map((r) => [r.name, r]));
console.error("\nscenario     totalPSS(MB)  jsHeap(MB)  workers  frames");
for (const r of results) {
    console.error(
        `${r.name.padEnd(12)} ${String(r.totalPssMB ?? "-").padStart(10)}  ${String(
            r.mainRealmJsHeapMB ?? "-",
        ).padStart(10)}  ${String(r.workers ?? "-").padStart(7)}  ${String(
            r.frames ?? "-",
        ).padStart(6)}`,
    );
}
const [lo, hi] = opts.counts;
if (hi > lo) {
    for (const kind of [
        "direct",
        "iframe",
        "iframe-xorigin",
        "shared",
        "iframe-shared",
        "workers-parse",
        "workers-init",
    ]) {
        const a = byName[`${kind}-${lo}`];
        const b = byName[`${kind}-${hi}`];
        if (a?.totalPssMB != null && b?.totalPssMB != null) {
            const marginal = Math.round(
                (b.totalPssMB - a.totalPssMB) / (hi - lo),
            );
            console.error(
                `marginal cost per additional ${kind} instance: ~${marginal} MB`,
            );
        }
    }
}
const windowedLo = byName["windowed-8-3"];
const windowedHi = byName["windowed-16-3"];
if (windowedLo?.totalPssMB != null && windowedHi?.totalPssMB != null) {
    console.error(
        `marginal cost per additional PARKED instance (windowed@3): ~${Math.round(
            (windowedHi.totalPssMB - windowedLo.totalPssMB) / 8,
        )} MB`,
    );
}
// One viewer with the small document: in its own realm for the JS core, in
// an iframe for the Rust and cells cores (the only embedding they have).
const small = byName["direct-1"] ?? byName["iframe-1"];
for (const size of opts.sizes) {
    const big = byName[`repeat-${size}`];
    if (small?.totalPssMB != null && big?.totalPssMB != null) {
        console.error(
            `document-scaling cost of repeat-${size} (~${5 * size} components) ` +
                `over the small document: ~${big.totalPssMB - small.totalPssMB} MB`,
        );
    }
}
