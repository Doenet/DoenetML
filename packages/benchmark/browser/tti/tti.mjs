// TTI of the prototype viewer (cells core) over a throttled network, cold
// then warm cache. Drives browser/rust-viewer , served by
// serve.mjs. Writes one JSON line per visit to .bench/tti/results.jsonl.
// See METHOD.md, "The TTI layer".
//
// The other pages drive the standalone bundle instead: PAGE=embed as a host
// page loads it (embed.html), PAGE=cdn the same from another origin as
// jsDelivr serves it, PAGE=iframe through @doenet/doenetml-iframe
// (browser/iframe-embed). On them a point is dragged with the mouse, since
// they have no `__rust` to move it through.
//
// env: DOCS=a,b  NETS=none,fast4g,slow4g,phone  RUNS=3  VISITS=3  OUT=file
//      PAGE=bench|embed|cdn|iframe
//      CPU=4, how many times slower (default the network's own, else 1)
import { appendFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import {
    BASE,
    DOCS as DOCMETA,
    NETWORKS,
    NETWORK_CPU,
    launch,
    newContext,
    outDir,
} from "./common.mjs";
import { throttleCpu } from "./cpu-throttle.mjs";

const DOCS = (process.env.DOCS ?? Object.keys(DOCMETA).join(",")).split(",");
const NETS = (process.env.NETS ?? "none,fast4g").split(",");
const RUNS = Number(process.env.RUNS ?? 3);
const VISITS = Number(process.env.VISITS ?? 3);
const PAGE = process.env.PAGE ?? "bench";
const PAGE_PATH = {
    bench: "/rust/",
    embed: "/tti/embed.html",
    cdn: "/tti/cdn.html",
    iframe: "/iframe/",
}[PAGE];
if (!PAGE_PATH) throw new Error(`unknown PAGE ${PAGE}`);
for (const n of NETS)
    if (!(n in NETWORKS)) throw new Error(`unknown network ${n}`);
mkdirSync(outDir, { recursive: true });
const OUT = process.env.OUT ?? resolve(outDir, "results.jsonl");
for (const d of DOCS) if (!DOCMETA[d]) throw new Error(`unknown document ${d}`);

/** Runs in the page before any of its scripts. */
function initScript({ doc, arm, embed, iframe }) {
    // It runs in the iframe too, when the viewer is in one, but once: in the
    // blank document the iframe has before its own, whose window the two
    // share. What a document holds (animation frames, observers) ends with
    // that one, so the page starts what watches the iframe's document. The
    // code that touches its nodes is the iframe's own (`__ttiWatch`): a node
    // the page's code meets first is an element of the page's realm, which
    // the viewer's `instanceof Element` refuses.
    const inFrame = window !== window.top;
    const viewerWindow = () => (iframe ? window.frames[0] : window);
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
        w.addEventListener("message", (e) => {
            if (T.move && e.data?.id === T.move.id)
                T.move.answer ??= performance.now();
            T.wmsg.length < 5000 && T.wmsg.push(performance.now());
        });
        const post = w.postMessage.bind(w);
        w.postMessage = (...a) => {
            // The first action that moves something, by its Comlink id.
            const action = a[0]?.argumentList?.[0]?.value?.actionName;
            if (/^move/.test(action))
                T.move ??= { id: a[0].id, sent: performance.now() };
            T.wsend.length < 5000 && T.wsend.push(performance.now());
            return post(...a);
        };
        return w;
    };
    window.Worker.prototype = W.prototype;
    // Typeset math: MathJax 4 puts each in an mjx-container. Called each
    // frame; returns whether the interaction's target is on screen.
    let observed;
    window.__ttiWatch = () => {
        if (document !== observed) {
            observed = document;
            new MutationObserver((ms) => {
                const now = performance.now();
                for (const m of ms)
                    for (const n of m.addedNodes)
                        if (
                            n.nodeType === 1 &&
                            (n.tagName === "MJX-CONTAINER" ||
                                n.querySelector?.("mjx-container"))
                        ) {
                            T.mjx.push(now);
                        }
                T.lastMutation = now;
            }).observe(document, {
                subtree: true,
                childList: true,
                characterData: true,
            });
        }
        return !arm || !!document.querySelector(arm);
    };
    window.__ttiArmed = () => {
        mark("armed");
        requestAnimationFrame(() => mark("armedFrame"));
    };
    if (inFrame) return;
    window.__ttiWatch();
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
        const w = viewerWindow();
        const onScreen = w?.__ttiWatch?.();
        if (onScreen && (rust?.ready || ready)) w.__ttiArmed();
        else requestAnimationFrame(check);
    };
    requestAnimationFrame(check);
}

/** Move every time of an iframe's record by `by` ms. */
function shiftTimes(T, by) {
    const shift = (o, keys) => {
        for (const k of keys) if (o[k]) o[k] += by;
    };
    shift(T.marks, Object.keys(T.marks));
    shift(T, ["lcp"]);
    for (const w of T.wasm) shift(w, ["start", "end", "err"]);
    for (const w of T.workers) shift(w, ["t"]);
    for (const r of T.res) shift(r, ["start", "ttfb", "end"]);
    for (const l of T.longtasks) l[0] += by;
    T.mjx = T.mjx.map((t) => t + by);
}

async function visit(context, doc, net, kind, cpu) {
    const meta = DOCMETA[doc];
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    await cdp.send("Network.enable");
    if (NETWORKS[net])
        await cdp.send("Network.emulateNetworkConditions", {
            offline: false,
            ...NETWORKS[net],
        });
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
    // Without `__rust` to move a point through, the mouse drags it.
    const drag = PAGE === "bench" ? undefined : meta.drag;
    await page.addInitScript(initScript, {
        doc,
        arm: drag ?? meta.arm ?? null,
        embed: PAGE !== "bench",
        iframe: PAGE === "iframe",
    });
    const t = Date.now();
    await page.goto(
        PAGE === "bench" ? `${BASE}/rust/` : `${BASE}${PAGE_PATH}?doc=${doc}`,
        { waitUntil: "commit" },
    );
    const origin = await page.evaluate(() => performance.timeOrigin);
    let tti = null,
        feedback = null,
        error = null;
    // Where the viewer is: the page, or its iframe.
    let frame = page.mainFrame();
    try {
        await page.waitForFunction(
            () =>
                [window, ...Array.from(window.frames)].some(
                    (w) => w.__tti?.marks.armedFrame || w.__tti?.error,
                ),
            null,
            { polling: 50, timeout: 240_000 },
        );
        if (PAGE === "iframe") frame = page.frames()[1];
        error = await frame.evaluate(() => window.__tti.error ?? null);
        if (!error && drag) tti = await dragPoint(page, frame, drag);
        else if (!error && meta.interact)
            tti = await interact(page, frame, meta);
        if (tti && !tti.timeout && meta.check)
            feedback = await checkWork(page, frame, meta);
    } catch (e) {
        error = String(e).slice(0, 300);
    }
    const loadTimings = await page
        .evaluate(() => window.__rust?.loadTimings?.())
        .catch(() => null);
    // Let MathJax finish.
    await page.waitForTimeout(meta.settle ?? 1500);
    const readRecord = () => {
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
            timeOrigin: performance.timeOrigin,
        };
    };
    const T = await frame.evaluate(readRecord);
    if (frame !== page.mainFrame()) {
        // The iframe's clock starts when it does: everything is told from
        // the page's navigation.
        const by = T.timeOrigin - origin;
        shiftTimes(T, by);
        for (const event of [tti, feedback])
            for (const k in event)
                if (typeof event[k] === "number") event[k] += by;
        const host = await page.evaluate(readRecord);
        T.res.unshift(...host.res);
        T.marks.docFetched = host.marks.docFetched;
        T.marks.entryEvaluated = host.marks.entryEvaluated;
        T.marks.flatDast = host.marks.flatDast;
        T.navTransfer = host.navTransfer;
    }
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
        cpu,
        error,
        marks: T.marks,
        tti,
        feedback,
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

/** Drag the point `target` with the mouse until the viewer sends the core a
 * move (a graph takes the first movement as the start of a drag and sends
 * nothing for it); resolves with the times of the movement it sent, and of
 * the core's answer on screen. */
async function dragPoint(page, frame, target) {
    const box = await frame.locator(target).first().boundingBox();
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    await frame.evaluate(() => {
        const T = window.__tti;
        document.addEventListener(
            "pointermove",
            () => {
                if (!T.move) T.keyAt = performance.now();
            },
            { capture: true },
        );
    });
    await page.mouse.move(x, y);
    await page.mouse.down();
    for (let step = 1; step <= 20; step++) {
        await page.mouse.move(x + 3 * step, y - 2 * step);
        if (await frame.evaluate(() => !!window.__tti.move)) break;
    }
    const answer = await frame.evaluate(
        () =>
            new Promise((ok) => {
                const T = window.__tti;
                const t0 = performance.now();
                const poll = () => {
                    if (T.move?.answer)
                        requestAnimationFrame(() =>
                            requestAnimationFrame(() =>
                                ok({
                                    key: T.keyAt,
                                    sent: T.move.sent,
                                    answer: T.move.answer,
                                    frame: performance.now(),
                                }),
                            ),
                        );
                    else if (performance.now() - t0 > 30000)
                        ok({ key: T.keyAt, timeout: true });
                    else setTimeout(poll, 2);
                };
                poll();
            }),
    );
    await page.mouse.up();
    return answer;
}

/** In `frame`, note when the next `event` comes, as `__tti.keyAt`. */
function noteNext(frame, event) {
    return frame.evaluate((event) => {
        const T = window.__tti;
        T.keyAt = null;
        document.addEventListener(
            event,
            () => (T.keyAt ??= performance.now()),
            { capture: true, once: true },
        );
    }, event);
}

/** Interact once, as early as the page allows; resolves with the time
 * (the frame's clock) the core's answer reached the screen. */
async function interact(page, frame, meta) {
    if (meta.interact.type === "key") {
        await frame.focus(meta.arm);
        await noteNext(frame, "keydown");
        await page.keyboard.press(meta.interact.key);
        // The core's answer: the first message from the worker after the key's
        // first message to it, and the frame after it.
        return await frame.evaluate(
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
                        else if (performance.now() - t0 > 30000)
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

/** Press Enter in the answer just typed into; resolves with the time its
 * Check Work button showed a result. */
async function checkWork(page, frame, meta) {
    await noteNext(frame, "keydown");
    await page.keyboard.press("Enter");
    return await frame.evaluate(
        (button) =>
            new Promise((ok) => {
                const key = window.__tti.keyAt;
                const t0 = performance.now();
                const poll = () => {
                    const shown = document.querySelector(button)?.className;
                    if (/check-work-(correct|incorrect|partial)/.test(shown))
                        requestAnimationFrame(() =>
                            requestAnimationFrame(() =>
                                ok({ key, frame: performance.now() }),
                            ),
                        );
                    else if (performance.now() - t0 > 30000)
                        ok({ key, timeout: true });
                    else setTimeout(poll, 2);
                };
                poll();
            }),
        meta.check,
    );
}

const browser = await launch();
for (const doc of DOCS)
    for (const net of NETS) {
        const cpu = Number(process.env.CPU ?? NETWORK_CPU[net] ?? 1);
        const stopThrottle = await throttleCpu(browser, cpu);
        for (let run = 0; run < RUNS; run++) {
            const context = await newContext(browser);
            for (let v = 0; v < VISITS; v++) {
                const kind = ["cold", "warm", "hot"][v] ?? `v${v}`;
                const rec = await visit(context, doc, net, kind, cpu);
                rec.run = run;
                appendFileSync(OUT, JSON.stringify(rec) + "\n");
                const m = rec.marks;
                console.log(
                    `${doc} ${net} ${kind} r${run}: fcp ${m.fcp?.toFixed(0)} entry ${m.entryEvaluated?.toFixed(0)} flatDast ${m.flatDast?.toFixed(0)} mjx ${rec.mjxFirst?.toFixed(0)} tti ${rec.tti?.frame?.toFixed(0)} feedback ${rec.feedback?.frame?.toFixed(0)} ${rec.error ?? ""}`,
                );
            }
            await context.close();
        }
        await stopThrottle();
    }
await browser.close();
