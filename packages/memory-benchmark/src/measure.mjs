/**
 * Memory benchmark for embedded DoenetML.
 *
 * Serves the prototype viewer's page on the cells core locally, loads it in
 * headless Chromium under several embedding scenarios, and reports memory per
 * scenario:
 *
 *   - blank      baseline browser with no DoenetML
 *   - iframe-N   N viewers in one same-origin iframe each
 *
 * Primary metric (Linux only): PSS summed over the whole browser process
 * tree, read from /proc/<pid>/smaps_rollup. PSS divides shared pages among
 * the processes sharing them, so the total is not inflated by shared
 * memory the way summed RSS would be. On other platforms only the
 * renderer-reported JS heap is available.
 *
 * Beside it, `totalPssAllGcMB`: the same total read again after a forced GC
 * in every worker as well as the page. The primary figure forces it in the
 * page only, so it also counts what idle workers have not collected (MathJax's
 * speech worker leaves most of its start-up as garbage); the second figure is
 * what the viewers hold once that is gone. Both are reported; the budget is
 * read against the primary one.
 *
 * Document-scaling scenarios (`repeat-S`) render one viewer with a generated
 * document containing S `<repeatForSequence>` iterations (~5 components plus
 * strings each), so worker-side costs that grow with component count show up.
 *
 * Usage:
 *   npm run benchmark -w @doenet/memory-benchmark
 *   node src/measure.mjs [--counts 1,4] [--sizes 25,250]
 *                        [--doenetml path/to/doc.doenetml] [--only regex]
 *                        [--shared-core]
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
// The prototype viewer's page (packages/benchmark's, at ?core=cells); it
// loads the core workers from /doenetml-worker/.
const VIEWER_DIST = path.resolve(
    HERE,
    "../../benchmark/browser/rust-viewer/dist",
);
const PAGES = path.resolve(HERE, "../pages");
// The core worker bundle, served at /doenetml-worker/ for what the cells
// worker's folder lacks.
const WORKER_DIST = path.dirname(
    require.resolve("@doenet/doenetml-worker/index.js"),
);
// The cells core's worker, built apart from the others and served beside
// them at /doenetml-worker/.
const CELLS_WORKER_DIST = path.dirname(
    require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
);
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
        sharedCore: false,
        sharedSpeech: false,
    };
    for (let i = 0; i < args.length; i++) {
        if (args[i] === "--counts") {
            opts.counts = args[++i].split(",").filter(Boolean).map(Number);
        } else if (args[i] === "--sizes") {
            opts.sizes = args[++i].split(",").filter(Boolean).map(Number);
        } else if (args[i] === "--doenetml") {
            opts.doenetML = fs.readFileSync(args[++i], "utf8");
        } else if (args[i] === "--shared-core") {
            // Also run `shared-core-N`: the iframes' cores on one worker.
            opts.sharedCore = true;
        } else if (args[i] === "--shared-speech") {
            // Also run `shared-speech-N`: the iframes' MathJax speech
            // workers as one, each viewer keeping its own core worker.
            opts.sharedSpeech = true;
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

/** Serve the viewer page, the core workers and the scenario pages on an ephemeral port. */
function startServer(docs) {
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
        if (url.pathname === "/doenetml-source") {
            // Scenario pages fetch their document source from here; ?doc=
            // selects among the default and generated repeat documents.
            const doc = url.searchParams.get("doc") ?? "default";
            if (!(doc in docs)) {
                res.writeHead(404);
                res.end("unknown doc: " + doc);
                return;
            }
            res.writeHead(200, { "content-type": "text/plain" });
            res.end(docs[doc]);
            return;
        }
        let root, rel;
        if (url.pathname.startsWith("/doenetml-worker/")) {
            // Where the prototype's page loads the core workers from.
            rel = url.pathname.slice("/doenetml-worker/".length);
            root = fs.existsSync(path.join(CELLS_WORKER_DIST, rel))
                ? CELLS_WORKER_DIST
                : WORKER_DIST;
        } else if (url.pathname.startsWith("/rust/")) {
            // The page's path in packages/benchmark's build.
            root = VIEWER_DIST;
            rel = url.pathname.slice("/rust/".length) || "index.html";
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
        });
        fs.createReadStream(filePath).pipe(res);
    });
    return new Promise((resolve) => {
        server.listen(0, "127.0.0.1", () => {
            resolve({ server, port: server.address().port });
        });
    });
}

/**
 * Force a GC in every worker the page's frames started (the core's and
 * MathJax's speech workers), through the page target's children; resolves
 * once each has answered or a few seconds have passed.
 */
async function collectGarbageInWorkers(client, page) {
    const attached = [];
    client.on("Target.attachedToTarget", (e) => attached.push(e));
    const pending = new Map();
    client.on("Target.receivedMessageFromTarget", (m) => {
        const msg = JSON.parse(m.message);
        pending.get(msg.id)?.();
        pending.delete(msg.id);
    });
    await client.send("Target.setAutoAttach", {
        autoAttach: true,
        waitForDebuggerOnStart: false,
        flatten: false,
    });
    await page.waitForTimeout(1_000);
    let id = 0;
    await Promise.all(
        attached
            .filter((e) => e.targetInfo.type === "worker")
            .map(
                (e) =>
                    new Promise((done) => {
                        const msgId = ++id;
                        pending.set(msgId, done);
                        setTimeout(done, 5_000);
                        client
                            .send("Target.sendMessageToTarget", {
                                sessionId: e.sessionId,
                                message: JSON.stringify({
                                    id: msgId,
                                    method: "HeapProfiler.collectGarbage",
                                }),
                            })
                            .catch(done);
                    }),
            ),
    );
    return attached.filter((e) => e.targetInfo.type === "worker").length;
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

        // What each worker is: MathJax starts a speech worker (from a blob
        // URL, with the speech rule engine's `SRE` global) per document it
        // typesets, one per iframe; its cost per worker is in the README.
        const workerKinds = {};
        for (const w of page.workers()) {
            const speech = await w
                .evaluate(() => typeof self.SRE !== "undefined")
                .catch(() => false);
            const kind = speech
                ? "speech"
                : new URL(w.url()).pathname.split("/").pop() || w.url();
            workerKinds[kind] = (workerKinds[kind] ?? 0) + 1;
        }
        const result = {
            name,
            workers: page.workers().length,
            speechWorkers: workerKinds.speech ?? 0,
            workerKinds,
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
            // The second figure, read after the primary one so it cannot
            // change it: the same total once every worker has collected too.
            result.gcWorkers = await collectGarbageInWorkers(client, page);
            await page.waitForTimeout(POST_GC_MS);
            result.totalPssAllGcMB = pssByProcessType(pids).totalPssMB;
        }
        return result;
    } finally {
        await context.close();
        fs.rmSync(userDataDir, { recursive: true, force: true });
    }
}

const opts = parseArgs();

if (!fs.existsSync(path.join(VIEWER_DIST, "index.html"))) {
    console.error(
        `Built prototype viewer page not found at ${VIEWER_DIST}.\n` +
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

const { server, port } = await startServer(docs);
const base = `http://127.0.0.1:${port}`;
// The prototype viewer has no embed API, so each viewer is a same-origin
// iframe of its page.
const scenarios = [
    { name: "blank", url: `${base}/blank.html`, expectInitialized: 0 },
    ...opts.counts.map((n) => ({
        name: `iframe-${n}`,
        url: `${base}/cells-iframes.html?n=${n}`,
        expectInitialized: n,
    })),
    ...(opts.sharedCore ? opts.counts : []).map((n) => ({
        name: `shared-core-${n}`,
        url: `${base}/cells-iframes.html?n=${n}&sharedCore=parent`,
        expectInitialized: n,
    })),
    ...(opts.sharedSpeech ? opts.counts : []).map((n) => ({
        name: `shared-speech-${n}`,
        url: `${base}/cells-iframes.html?n=${n}&sharedSpeech=parent`,
        expectInitialized: n,
    })),
    ...opts.sizes.map((size) => ({
        name: `repeat-${size}`,
        url: `${base}/cells-iframes.html?n=1&doc=repeat-${size}`,
        expectInitialized: 1,
    })),
].filter((s) => !opts.only || opts.only.test(s.name));

const results = [];
for (let i = 0; i < scenarios.length; i++) {
    const s = scenarios[i];
    process.stderr.write(`Running ${s.name} ...\n`);
    try {
        results.push({ core: "cells", ...(await runScenario(s, i)) });
    } catch (e) {
        results.push({
            core: "cells",
            name: s.name,
            error: String(e).slice(0, 300),
        });
    }
}
server.close();

console.log(JSON.stringify(results, null, 2));

// Human-readable summary with per-viewer marginal costs.
const byName = Object.fromEntries(results.map((r) => [r.name, r]));
console.error(
    "\nscenario     totalPSS(MB)  all-GC(MB)  jsHeap(MB)  workers  speech  frames",
);
for (const r of results) {
    console.error(
        `${r.name.padEnd(12)} ${String(r.totalPssMB ?? "-").padStart(10)}  ${String(
            r.totalPssAllGcMB ?? "-",
        ).padStart(10)}  ${String(r.mainRealmJsHeapMB ?? "-").padStart(
            10,
        )}  ${String(r.workers ?? "-").padStart(7)}  ${String(
            r.speechWorkers ?? "-",
        ).padStart(6)}  ${String(r.frames ?? "-").padStart(6)}`,
    );
}
const [lo, hi] = opts.counts;
if (hi > lo) {
    const a = byName[`iframe-${lo}`];
    const b = byName[`iframe-${hi}`];
    if (a?.totalPssMB != null && b?.totalPssMB != null) {
        const marginal = Math.round((b.totalPssMB - a.totalPssMB) / (hi - lo));
        console.error(
            `marginal cost per additional viewer: ~${marginal} MB (budget 20 MB)`,
        );
    }
    if (a?.totalPssAllGcMB != null && b?.totalPssAllGcMB != null) {
        const marginal = Math.round(
            (b.totalPssAllGcMB - a.totalPssAllGcMB) / (hi - lo),
        );
        console.error(
            `  with GC in every worker too: ~${marginal} MB per additional viewer`,
        );
    }
}
const small = byName["iframe-1"];
for (const size of opts.sizes) {
    const big = byName[`repeat-${size}`];
    if (small?.totalPssMB != null && big?.totalPssMB != null) {
        console.error(
            `document-scaling cost of repeat-${size} (~${5 * size} components) ` +
                `over the small document: ~${big.totalPssMB - small.totalPssMB} MB`,
        );
    }
}
