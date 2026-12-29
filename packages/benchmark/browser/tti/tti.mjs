// TTI of the prototype viewer (cells core) over a throttled network, cold
// then warm cache. Drives browser/rust-viewer (?core=cells), served by
// serve.mjs. Writes one JSON line per visit to .bench/tti/results.jsonl.
// See METHOD.md, "The TTI layer".
//
// PAGE=embed drives the prototype's standalone build instead
// (browser/tti/embed.html, as a host page loads it); a `move` document
// there is timed to its first render, since the page has no `__rust`.
//
// env: DOCS=a,b  NETS=none,fast4g,slow4g  RUNS=3  VISITS=3  CPU=1  OUT=file
//      PAGE=bench|embed
import { appendFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import {
    BASE,
    DOCS as DOCMETA,
    NETWORKS,
    launch,
    newContext,
    outDir,
} from "./common.mjs";

const DOCS = (process.env.DOCS ?? Object.keys(DOCMETA).join(",")).split(",");
const NETS = (process.env.NETS ?? "none,fast4g").split(",");
const RUNS = Number(process.env.RUNS ?? 3);
const VISITS = Number(process.env.VISITS ?? 3);
const CPU = Number(process.env.CPU ?? 1);
const PAGE = process.env.PAGE ?? "bench";
const PAGE_PATH = { bench: "/rust/", embed: "/tti/embed.html" }[PAGE];
if (!PAGE_PATH) throw new Error(`unknown PAGE ${PAGE}`);
mkdirSync(outDir, { recursive: true });
const OUT = process.env.OUT ?? resolve(outDir, "results.jsonl");
for (const d of DOCS) if (!DOCMETA[d]) throw new Error(`unknown document ${d}`);

/** Runs in the page before any of its scripts. */
function initScript({ doc, arm, embed }) {
    const T = (window.__tti = {
        marks: {},
        wasm: [],
        workers: [],
        wmsg: [],
        wsend: [],
        mjx: [],
        lcp: 0,
        longtasks: [],
    });
    const mark = (k) => (T.marks[k] ??= performance.now());
    new PerformanceObserver((l) => {
        for (const e of l.getEntries())
            if (e.name === "first-contentful-paint") T.marks.fcp = e.startTime;
    }).observe({ type: "paint", buffered: true });
    new PerformanceObserver((l) => {
        for (const e of l.getEntries()) T.lcp = e.startTime;
    }).observe({ type: "largest-contentful-paint", buffered: true });
    new PerformanceObserver((l) => {
        for (const e of l.getEntries())
            T.longtasks.push([e.startTime, e.duration]);
    }).observe({ type: "longtask", buffered: true });
    // WebAssembly on the main thread.
    for (const fn of [
        "compileStreaming",
        "compile",
        "instantiate",
        "instantiateStreaming",
    ]) {
        const orig = WebAssembly[fn];
        WebAssembly[fn] = function (...a) {
            const rec = { fn, start: performance.now() };
            T.wasm.push(rec);
            const p = orig.apply(this, a);
            p.then(
                () => (rec.end = performance.now()),
                () => (rec.err = performance.now()),
            );
            return p;
        };
    }
    // Workers: creation and every message each way.
    const W = window.Worker;
    window.Worker = function (url, opts) {
        const w = new W(url, opts);
        T.workers.push({ url: String(url), t: performance.now() });
        w.addEventListener(
            "message",
            () => T.wmsg.length < 5000 && T.wmsg.push(performance.now()),
        );
        const post = w.postMessage.bind(w);
        w.postMessage = (...a) => {
            T.wsend.length < 5000 && T.wsend.push(performance.now());
            return post(...a);
        };
        return w;
    };
    window.Worker.prototype = W.prototype;
    // Typeset math: MathJax 4 puts each in an mjx-container.
    new MutationObserver((ms) => {
        for (const m of ms)
            for (const n of m.addedNodes)
                if (
                    n.nodeType === 1 &&
                    (n.tagName === "MJX-CONTAINER" ||
                        n.querySelector?.("mjx-container"))
                ) {
                    T.mjx.push(performance.now());
                }
        T.lastMutation = performance.now();
    }).observe(document, {
        subtree: true,
        childList: true,
        characterData: true,
    });
    // The document's source, fetched as a host would, at navigation.
    const text = fetch(`/doc/${doc}.doenet`)
        .then((r) => r.text())
        .then((t) => (mark("docFetched"), t));
    let rust;
    let ready = false;
    if (embed) {
        // embed.html: takes the source from here, sets `__embedStart` once
        // the bundle has evaluated and `__initialized` at the first render.
        window.__ttiDoc = text;
        for (const [key, name] of [
            ["__embedStart", "entryEvaluated"],
            ["__initialized", "flatDast"],
        ]) {
            let value;
            Object.defineProperty(window, key, {
                configurable: true,
                get: () => value,
                set(v) {
                    value = v;
                    mark(name);
                    if (name === "flatDast") ready = true;
                },
            });
        }
    }
    Object.defineProperty(window, "__rust", {
        configurable: true,
        get: () => rust,
        set(v) {
            rust = v;
            mark("entryEvaluated");
            text.then((t) => {
                mark("loadSource");
                return v.loadSource(t);
            }).then(
                () => mark("flatDast"),
                (e) => (T.error = String(e)),
            );
        },
    });
    // Armed: the document has rendered and the interaction's target is on
    // screen; the driver then interacts.
    const check = () => {
        const ok =
            (rust?.ready || ready) && (!arm || document.querySelector(arm));
        if (ok) {
            mark("armed");
            requestAnimationFrame(() => mark("armedFrame"));
        } else requestAnimationFrame(check);
    };
    requestAnimationFrame(check);
}

async function visit(context, doc, net, kind) {
    const meta = DOCMETA[doc];
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    await cdp.send("Network.enable");
    if (NETWORKS[net])
        await cdp.send("Network.emulateNetworkConditions", {
            offline: false,
            ...NETWORKS[net],
        });
    if (CPU > 1)
        await cdp.send("Emulation.setCPUThrottlingRate", { rate: CPU });
    // The waterfall, by CDP (covers the page; workers are attached below).
    const reqs = new Map();
    const track = (session, who) => {
        session.on("Network.requestWillBeSent", (e) => {
            reqs.set(e.requestId, {
                who,
                url: e.request.url,
                start: e.timestamp,
                wall: e.wallTime,
            });
        });
        session.on("Network.responseReceived", (e) => {
            const r = reqs.get(e.requestId);
            if (r)
                Object.assign(r, {
                    status: e.response.status,
                    fromCache:
                        e.response.fromDiskCache ||
                        e.response.fromPrefetchCache ||
                        e.response.fromServiceWorker ||
                        false,
                    encoding: e.response.headers["content-encoding"],
                    ttfb: e.timestamp,
                });
        });
        session.on("Network.requestServedFromCache", (e) => {
            const r = reqs.get(e.requestId);
            if (r) r.memoryCache = true;
        });
        session.on("Network.loadingFinished", (e) => {
            const r = reqs.get(e.requestId);
            if (r)
                Object.assign(r, {
                    end: e.timestamp,
                    bytes: e.encodedDataLength,
                });
        });
    };
    track(cdp, "page");
    // Dedicated workers' requests.
    await cdp.send("Target.setAutoAttach", {
        autoAttach: true,
        waitForDebuggerOnStart: false,
        flatten: true,
    });
    page.on("worker", () => {});
    // The embed has no `__rust` to move a point through: its graph's TTI
    // is the first render.
    const interacts =
        meta.interact && (PAGE === "bench" || meta.interact.type === "key");
    await page.addInitScript(initScript, {
        doc,
        arm:
            interacts || meta.interact?.type !== "move"
                ? (meta.arm ?? null)
                : null,
        embed: PAGE === "embed",
    });
    const t = Date.now();
    await page.goto(
        PAGE === "bench"
            ? `${BASE}/rust/?core=cells`
            : `${BASE}${PAGE_PATH}?doc=${doc}`,
        { waitUntil: "commit" },
    );
    const origin = await page.evaluate(() => performance.timeOrigin);
    let tti = null,
        error = null;
    try {
        await page.waitForFunction(
            () => window.__tti.marks.armedFrame || window.__tti.error,
            null,
            { polling: 50, timeout: 120_000 },
        );
        error = await page.evaluate(() => window.__tti.error ?? null);
        if (!error && interacts) tti = await interact(page, meta);
    } catch (e) {
        error = String(e).slice(0, 300);
    }
    const loadTimings = await page
        .evaluate(() => window.__rust?.loadTimings?.())
        .catch(() => null);
    // Let MathJax finish.
    await page.waitForTimeout(meta.settle ?? 1500);
    const T = await page.evaluate(() => {
        const nav = performance.getEntriesByType("navigation")[0];
        const res = performance.getEntriesByType("resource").map((e) => ({
            url: e.name.replace(location.origin, ""),
            start: e.startTime,
            ttfb: e.responseStart,
            end: e.responseEnd,
            transfer: e.transferSize,
            encoded: e.encodedBodySize,
            decoded: e.decodedBodySize,
            init: e.initiatorType,
        }));
        return {
            ...window.__tti,
            res,
            navTransfer: nav?.transferSize,
            navResponseStart: nav?.responseStart,
            navDCL: nav?.domContentLoadedEventEnd,
            nowAtEnd: performance.now(),
        };
    });
    // CDP timestamps are monotonic seconds; align with the page clock by the
    // navigation request (wallTime) against timeOrigin.
    const navReq = [...reqs.values()].find(
        (r) => r.url.startsWith(`${BASE}${PAGE_PATH}`) && r.wall,
    );
    const toPage = (ts) =>
        navReq
            ? (ts - navReq.start) * 1000 + (navReq.wall * 1000 - origin)
            : null;
    const waterfall = [...reqs.values()].map((r) => ({
        url: r.url.replace(BASE, ""),
        who: r.who,
        status: r.status,
        enc: r.encoding,
        cache: r.memoryCache
            ? "memory"
            : r.fromCache
              ? "disk"
              : r.status === 304
                ? "304"
                : "net",
        bytes: r.bytes ?? 0,
        start: toPage(r.start),
        ttfb: r.ttfb && toPage(r.ttfb),
        end: r.end && toPage(r.end),
    }));
    const rec = {
        doc,
        page: PAGE,
        net,
        kind,
        cpu: CPU,
        error,
        marks: T.marks,
        tti,
        lcp: T.lcp,
        mjxFirst: T.mjx[0] ?? null,
        mjxLast: T.mjx.at(-1) ?? null,
        mjxCount: T.mjx.length,
        wasm: T.wasm,
        workers: T.workers,
        longtasks: T.longtasks,
        res: T.res,
        loadTimings,
        waterfall,
        wall: Date.now() - t,
    };
    await page.close();
    return rec;
}

/** Interact once, as early as the page allows; resolves with the time
 * (page clock) the core's answer reached the screen. */
async function interact(page, meta) {
    if (meta.interact.type === "key") {
        await page.focus(meta.arm);
        const before = await page.evaluate(() => {
            const T = window.__tti;
            T.keyAt = null;
            document.addEventListener(
                "keydown",
                () => (T.keyAt ??= performance.now()),
                { capture: true, once: true },
            );
            return T.wmsg.length;
        });
        await page.keyboard.press(meta.interact.key);
        // The core's answer: the first message from the worker after the key's
        // first message to it, and the frame after it.
        return await page.evaluate(
            () =>
                new Promise((ok) => {
                    const T = window.__tti;
                    const t0 = performance.now();
                    const poll = () => {
                        const sent = T.wsend.find((s) => s >= T.keyAt);
                        const got =
                            sent != null && T.wmsg.find((m) => m > sent);
                        if (got)
                            requestAnimationFrame(() =>
                                requestAnimationFrame((ft) =>
                                    ok({
                                        key: T.keyAt,
                                        sent,
                                        answer: got,
                                        frame: performance.now(),
                                    }),
                                ),
                            );
                        else if (performance.now() - t0 > 10000)
                            ok({ key: T.keyAt, timeout: true });
                        else setTimeout(poll, 2);
                    };
                    poll();
                }),
        );
    }
    if (meta.interact.type === "move") {
        return await page.evaluate(async (m) => {
            const r = window.__rust;
            const T = window.__tti;
            const at = performance.now();
            const idx = await r.resolve(m.target);
            await r.dispatch({
                component_idx: idx,
                actionName: "movePoint",
                args: { x: m.x, y: m.y },
            });
            await new Promise((ok) =>
                requestAnimationFrame(() => requestAnimationFrame(ok)),
            );
            return { key: at, frame: performance.now() };
        }, meta.interact);
    }
    return null;
}

const browser = await launch();
for (const doc of DOCS)
    for (const net of NETS)
        for (let run = 0; run < RUNS; run++) {
            const context = await newContext(browser);
            for (let v = 0; v < VISITS; v++) {
                const kind = ["cold", "warm", "hot"][v] ?? `v${v}`;
                const rec = await visit(context, doc, net, kind);
                rec.run = run;
                appendFileSync(OUT, JSON.stringify(rec) + "\n");
                const m = rec.marks;
                console.log(
                    `${doc} ${net} ${kind} r${run}: fcp ${m.fcp?.toFixed(0)} entry ${m.entryEvaluated?.toFixed(0)} flatDast ${m.flatDast?.toFixed(0)} mjx ${rec.mjxFirst?.toFixed(0)} tti ${rec.tti?.frame?.toFixed(0)} ${rec.error ?? ""}`,
                );
            }
            await context.close();
        }
await browser.close();
