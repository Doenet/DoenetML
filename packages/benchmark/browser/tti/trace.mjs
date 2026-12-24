// One traced cold visit per document, unthrottled network: where each
// thread's time goes (main thread, cells worker) by phase.
// env: DOCS=a,b  CPU=1
// Writes .bench/tti/trace-<doc>.json and trace-summary-cpu<CPU>.json.
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import {
    BASE,
    DOCS as DOCMETA,
    launch,
    newContext,
    outDir,
} from "./common.mjs";
const DOCS = (process.env.DOCS ?? Object.keys(DOCMETA).join(",")).split(",");
const CPU = Number(process.env.CPU ?? 1);
mkdirSync(outDir, { recursive: true });
const CATS = [
    "devtools.timeline",
    "disabled-by-default-devtools.timeline",
    "toplevel",
    "v8",
    "v8.execute",
    "disabled-by-default-v8.compile",
    "v8.wasm",
    "disabled-by-default-v8.gc",
    "blink",
    "blink.user_timing",
    "loading",
    "__metadata",
];

function kindOf(e) {
    const { name, cat = "" } = e;
    if (cat.includes("v8.gc") || /^(MinorGC|MajorGC|V8\.GC)/.test(name))
        return "gc";
    if (cat.includes("wasm") || /^(wasm\.|v8\.wasm)/.test(name)) return "wasm";
    if (
        cat.includes("v8.compile") ||
        /^(V8\.(Compile|Parse|PreParse|CollectSourcePositions|Maglev|Turbofan|Finalize)|v8\.compile)/.test(
            name,
        )
    )
        return "js compile";
    if (
        /^(FunctionCall|EvaluateScript|v8\.callFunction|v8\.evaluateModule|v8\.run|RunMicrotasks|TimerFire|FireAnimationFrame|EventDispatch|V8\.Execute|v8\.produceModuleCache|v8\.newInstance)/.test(
            name,
        )
    )
        return "js run";
    if (
        /^(UpdateLayoutTree|Layout|Document::UpdateStyleAndLayout|ScheduleStyleRecalculation|InvalidateLayout|ParseAuthorStyleSheet)/.test(
            name,
        )
    )
        return "style/layout";
    if (
        /^(Paint|PrePaint|Layerize|Commit|UpdateLayer|CompositeLayers|RasterTask|Decode)/.test(
            name,
        )
    )
        return "paint";
    if (/^(ParseHTML)/.test(name)) return "html";
    if (name === "RunTask" || name === "ThreadControllerImpl::RunTask")
        return "other";
    return null;
}

/** Self time per kind on one thread, within [from, to] (trace µs). */
function work(events, tid, from, to) {
    const xs = events
        .filter(
            (e) =>
                e.ph === "X" &&
                `${e.pid}:${e.tid}` === tid &&
                e.dur > 0 &&
                e.ts + e.dur > from &&
                e.ts < to,
        )
        .sort((a, b) => a.ts - b.ts || b.dur - a.dur);
    const totals = {};
    const stack = [];
    let cursor = null;
    const emit = (until) => {
        if (cursor === null || !stack.length) return;
        const s = Math.max(cursor, from),
            e = Math.min(until, to);
        if (e > s)
            totals[stack.at(-1).kind] =
                (totals[stack.at(-1).kind] ?? 0) + (e - s) / 1000;
    };
    const popUntil = (ts) => {
        while (stack.length && stack.at(-1).end <= ts) {
            const t = stack.pop();
            emit(t.end);
            cursor = t.end;
        }
    };
    for (const e of xs) {
        popUntil(e.ts);
        emit(e.ts);
        cursor = e.ts;
        stack.push({
            end: e.ts + e.dur,
            kind: kindOf(e) ?? stack.at(-1)?.kind ?? "other",
        });
    }
    popUntil(Infinity);
    for (const k in totals) totals[k] = Math.round(totals[k]);
    return totals;
}

const browser = await launch();
const out = {};
for (const doc of DOCS) {
    const context = await newContext(browser);
    const page = await context.newPage();
    if (CPU > 1) {
        const c = await context.newCDPSession(page);
        await c.send("Emulation.setCPUThrottlingRate", { rate: CPU });
    }
    await page.addInitScript(
        ({ doc, arm }) => {
            performance.mark("tti:anchor");
            const T = (window.__tti = { marks: {} });
            const mark = (k) => {
                if (T.marks[k] == null) {
                    T.marks[k] = performance.now();
                    performance.mark("tti:" + k);
                }
            };
            const text = fetch(`/doc/${doc}.doenet`).then((r) => r.text());
            let rust;
            Object.defineProperty(window, "__rust", {
                configurable: true,
                get: () => rust,
                set(v) {
                    rust = v;
                    mark("entryEvaluated");
                    text.then((t) => v.loadSource(t)).then(() =>
                        mark("flatDast"),
                    );
                },
            });
            const check = () => {
                if (rust?.ready && (!arm || document.querySelector(arm))) {
                    mark("armed");
                    requestAnimationFrame(() => mark("armedFrame"));
                } else requestAnimationFrame(check);
            };
            requestAnimationFrame(check);
        },
        { doc, arm: DOCMETA[doc].arm ?? null },
    );
    await browser.startTracing(page, { categories: CATS });
    await page.goto(`${BASE}/rust/?core=cells`, { waitUntil: "commit" });
    await page.waitForFunction(() => window.__tti.marks.armedFrame, null, {
        polling: 50,
        timeout: 120000,
    });
    await page.waitForTimeout(300);
    const marks = await page.evaluate(() => window.__tti.marks);
    const buf = await browser.stopTracing();
    const events = JSON.parse(buf.toString()).traceEvents;
    writeFileSync(resolve(outDir, `trace-${doc}.json`), buf);
    const names = new Map();
    for (const e of events)
        if (e.ph === "M" && e.name === "thread_name")
            names.set(`${e.pid}:${e.tid}`, e.args.name);
    const anchor = events.find((e) => e.name === "tti:anchor");
    const tid0 = `${anchor.pid}:${anchor.tid}`;
    const origin = anchor.ts; // page time ~0
    const at = (ms) => origin + ms * 1000;
    const phases = [
        ["nav→entry", 0, marks.entryEvaluated],
        ["entry→flatDast", marks.entryEvaluated, marks.flatDast],
        ["flatDast→armedFrame", marks.flatDast, marks.armedFrame],
    ];
    const threads = [...names].filter(
        ([k, n]) =>
            k.split(":")[0] === String(anchor.pid) &&
            (n === "CrRendererMain" || /Worker/.test(n)),
    );
    const res = { marks, threads: {} };
    for (const [tid, name] of threads) {
        res.threads[`${name} ${tid}`] = Object.fromEntries(
            phases.map(([p, a, b]) => [p, work(events, tid, at(a), at(b))]),
        );
    }
    // V8/wasm compile events of note
    res.wasm = events
        .filter((e) => /wasm/i.test(e.cat ?? "") && e.dur > 2000)
        .map((e) => [
            e.name,
            names.get(`${e.pid}:${e.tid}`),
            Math.round((e.ts - origin) / 1000),
            Math.round(e.dur / 1000),
        ])
        .slice(0, 30);
    out[doc] = res;
    console.log(doc, JSON.stringify(res, null, 1));
    await context.close();
}
writeFileSync(
    resolve(outDir, `trace-summary-cpu${CPU}.json`),
    JSON.stringify(out, null, 1),
);
await browser.close();
