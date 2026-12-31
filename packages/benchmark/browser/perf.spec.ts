// Browser end to end: each fixture in each core's viewer under headless
// Chromium. Load is text to first render; a drag is 60 real pointer moves
// with the latency of each measured as the time to the first animation
// frame in which the dragged point had moved on screen; other steps go
// through the core with the time to the next frame and the next paint.
// One record per (core, fixture) in the run's `browser.json` (the run the
// Node layer of the same day, machine and commit started, or a new one).
// The load has 120 s and the action 15 s, as in the Node layer; finding
// the dragged point on screen, which is not timed, has 120 s. This layer
// answers the budgets (METHOD.md), not the comparison between cores.
//
//   BENCH_MACHINE=<id> BENCH_CORES=javascript,rust,cells-prototype BENCH_FIXTURES=depth npm run browser
//
// `cells-prototype` is the cells core behind the prototype's renderers,
// through its bridge in its own worker (ADR 0020 in packages/cells-core).
// Runs before December 2026 also have `cells`, the cells core in its own
// viewer, since removed.
import { test, type Page } from "@playwright/test";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { listEnv } from "../src/env.mjs";
import { fixtureText, listFixtures, packageRoot } from "../src/fixtures.mjs";
import { appendRecord, openRun } from "../src/results.mjs";
import { quantile } from "../src/stats.mjs";

const CORES = listEnv("BENCH_CORES", "javascript,cells-prototype");
const only = process.env.BENCH_FIXTURES ? listEnv("BENCH_FIXTURES", "") : null;
const FIXTURES = listFixtures().filter(
    (m: any) => !only || only.includes(m.name) || only.includes(m.shape),
);
/** The longest the load and the action may take, as in the Node layer. */
const LOAD_MS = 120_000;
const STAGE_MS = 15_000;
/**
 * Finding the dragged point on screen is the harness's work, not the
 * core's, and the JS page reads every state variable for it, so it has the
 * 120 s of the Node layer's untimed stages.
 */
const LOCATE_MS = 120_000;
const DRAG_STEPS = 60;
const ROUNDS = 10;
const PAGE: Record<string, string> = {
    javascript: "http://localhost:4174/js.html",
    rust: "http://localhost:4175/rust/",
    "cells-prototype": "http://localhost:4175/rust/?core=cells",
};
/** Each core's adapter; the prototype's page has one for both its cores. */
const adapters: Record<string, string> = Object.fromEntries(
    [
        ["rust", "rust"],
        ["cells-prototype", "rust"],
    ].map(([core, adapter]) => [
        core,
        readFileSync(
            resolve(packageRoot, `browser/${adapter}-adapter.js`),
            "utf8",
        ),
    ]),
);
/** The cores whose adapters split each tick (`breakdown`): the cells core
 * behind the prototype's renderers (ADR 0020). */
const BREAKDOWN = new Set(["cells-prototype"]);
const BREAKDOWN_PARTS = [
    "core",
    "bridge",
    "hop",
    "react",
    "redraw",
    "total",
] as const;

/** The quantiles of each part of the ticks since the last clear. */
async function breakdown(page: Page) {
    const samples: Record<string, number>[] = await page.evaluate(() =>
        (window as any).__bench.breakdown(),
    );
    return Object.fromEntries(
        BREAKDOWN_PARTS.map((part) => [
            part,
            quantiles(samples.map((s) => s[part])),
        ]),
    );
}

const run = openRun({
    machine: process.env.BENCH_MACHINE,
    cores: CORES,
    layer: "browser",
    fixtures: FIXTURES.map((m: any) => m.name),
    load_timeout_ms: LOAD_MS,
    step_timeout_ms: STAGE_MS,
    session: process.env.BENCH_SESSION,
});
const out = run.records;

/** The quantiles of a sample, as every timing is recorded. */
function quantiles(xs: number[]) {
    const n = xs.filter(Number.isFinite).length;
    return n
        ? {
              n,
              p50_ms: quantile(xs, 0.5),
              p90_ms: quantile(xs, 0.9),
              p95_ms: quantile(xs, 0.95),
              max_ms: quantile(xs, 1),
          }
        : { n: 0 };
}

/** Reject after the budget; the stage reached is reported. */
function deadline<T>(p: Promise<T>, ms: number): Promise<T> {
    return Promise.race([
        p,
        new Promise<T>((_, no) =>
            setTimeout(() => no(new Error("timeout")), ms),
        ),
    ]);
}

/**
 * Drag with real pointer events. In the page, a frame poller records every
 * animation frame, and when the point's screen position changes; each
 * move's latency is the first such frame after the move. With `watch`, a
 * point the drag moves besides the dragged one (`follow`), it times that
 * point's frames the same way. Chromium coalesces moves while the main
 * thread is busy, so slow documents yield fewer samples than moves.
 */
async function drag(
    page: Page,
    target: string,
    [cx, cy]: [number, number],
    watch?: string,
) {
    await page.evaluate(
        ({ target, watch }) => {
            const b = (window as any).__bench;
            const w = window as any;
            w.__moves = [] as number[];
            w.__ticks = [] as number[];
            const names = watch ? [target, watch] : [target];
            w.__frames = names.map(() => [] as number[]);
            const last = names.map((n) => JSON.stringify(b.position(n)));
            const poll = (t: number) => {
                w.__ticks.push(t);
                names.forEach((n, i) => {
                    const now = JSON.stringify(b.position(n));
                    if (now !== last[i]) {
                        w.__frames[i].push(performance.now());
                        last[i] = now;
                    }
                });
                if (!w.__stopPoll) requestAnimationFrame(poll);
            };
            document.addEventListener(
                "pointermove",
                () => w.__moves.push(performance.now()),
                true,
            );
            requestAnimationFrame(poll);
        },
        { target, watch },
    );
    await page.mouse.move(cx, cy);
    await page.mouse.down();
    // Paced like a 60 Hz mouse, so a slow core is measured against real
    // input timing rather than a burst.
    for (let i = 1; i <= DRAG_STEPS; i++) {
        const a = (i / DRAG_STEPS) * Math.PI * 2;
        await page.mouse.move(
            cx + 120 * Math.sin(a),
            cy + 120 * Math.sin(2 * a),
        );
        await page.waitForTimeout(16);
    }
    await page.mouse.up();
    await page.waitForTimeout(150);
    return page.evaluate(() => {
        const w = window as any;
        w.__stopPoll = true;
        const moves: number[] = w.__moves;
        // Each frame in which a point moved answers every move since the
        // previous such frame; the lag the user saw is measured from the
        // oldest of them, since until this frame the display was that stale.
        function latencies(frames: number[]) {
            const out: number[] = [];
            let j = 0;
            for (const f of frames) {
                let oldest = -1;
                while (j < moves.length && moves[j] < f) {
                    if (oldest < 0) oldest = moves[j];
                    j++;
                }
                if (oldest >= 0) out.push(f - oldest);
            }
            return out;
        }
        // The frames the page drew from the first move to the last: how
        // smooth the drag looked, whatever the points did.
        const first = moves[0],
            end = moves[moves.length - 1];
        const ticks = (w.__ticks as number[]).filter(
            (t) => t >= first && t <= end,
        );
        const [frames, watched] = w.__frames as number[][];
        return {
            moves: moves.length,
            frames: frames.length,
            latencies: latencies(frames),
            span_ms: end - first,
            ticks: ticks.length,
            gaps: ticks.slice(1).map((t, i) => t - ticks[i]),
            watch: watched && {
                frames: watched.length,
                latencies: latencies(watched),
            },
        };
    });
}

/** Steps through the core, timed to the next frame and the next paint. */
async function actRounds(page: Page, steps: any[], rounds: number) {
    return page.evaluate(
        async ({ steps, rounds }) => {
            const b = (window as any).__bench;
            const out: Record<string, { frame: number[]; paint: number[] }> =
                {};
            for (let r = 0; r < rounds; r++) {
                for (const s of steps) {
                    const label = `${s.action} ${s.target}`;
                    out[label] ??= { frame: [], paint: [] };
                    const t = performance.now();
                    await b.act(s);
                    const f = await b.nextFrame();
                    await b.nextPaint();
                    out[label].frame.push(f - t);
                    out[label].paint.push(performance.now() - t);
                }
            }
            return out;
        },
        { steps, rounds },
    );
}

/** How long the page must stay unchanged for its first render to be
 * complete: longer than the renderers' lazy loading and MathJax's
 * typesetting take to start. */
const LOAD_QUIET_MS = 1_000;

/**
 * Installed in every page before its scripts: when the page last changed
 * (a DOM mutation other than MathQuill's blinking cursor), for
 * `settledLoad`.
 */
function watchChanges() {
    const w = window as any;
    w.__lastChange = 0;
    const blink = (m: MutationRecord) =>
        m.type === "attributes" &&
        m.target instanceof Element &&
        m.target.classList.contains("mq-cursor");
    const observe = () =>
        new MutationObserver((ms) => {
            if (ms.some((m) => !blink(m))) w.__lastChange = performance.now();
        }).observe(document.documentElement, {
            subtree: true,
            childList: true,
            characterData: true,
            attributes: true,
        });
    if (document.documentElement) observe();
    else document.addEventListener("DOMContentLoaded", observe);
}

/**
 * The load to the page's last change before it stayed unchanged for
 * `LOAD_QUIET_MS`, from the same start as `load_ms`: the whole first
 * render, whatever each viewer draws late (renderers loaded on demand,
 * MathJax's typesetting), measured the same way in both viewers, where
 * `load_ms` waits for an element each adapter names.
 */
async function settledLoad(page: Page) {
    return page.evaluate(
        (quiet) =>
            new Promise<number>((ok) => {
                const w = window as any;
                const check = () => {
                    if (performance.now() - w.__lastChange >= quiet)
                        ok(w.__lastChange - w.__bench.loadStart);
                    else setTimeout(check, 50);
                };
                check();
            }),
        LOAD_QUIET_MS,
    );
}

/** How long the page must stay unchanged after a keystroke for its answer
 * to be complete, and the longest a keystroke may take to settle. The quiet
 * window is longer than any debounce the viewers apply to typed input. */
const KEY_QUIET_MS = 500;
const KEY_MAX_MS = 5_000;
/** Each input's keys are typed this many times over, so an input with one
 * Enter has that many samples and its median, which the viewer check
 * compares, is no single press: one press of homework's `p12.ti` Enter read
 * 18.6 ms on one run and 30.0 on the next. */
const KEY_ROUNDS = 7;

/**
 * Type real keys into an input (`keys` in a manifest): `target` is the
 * input's name path, its field the element whose id is the input's with
 * `_input` (both viewers name it so), focused before the first key. Each
 * input's field can be named instead (`field`, an id) where its id is not
 * the name path's, as when an answer's text input is named for the answer.
 * Each key is pressed once the page has settled, and timed from its `keydown` to
 * two frames: `echo`, the first frame that showed any change (a DOM
 * mutation, or the field's value), and `settle`, the frame after the last
 * change before the page stayed quiet for `KEY_QUIET_MS`, which is when
 * the core's answer, if the key asked for one, is on screen. MathQuill's
 * cursor blinking is not a change.
 */
async function typeKeys(
    page: Page,
    input: { target: string; keys: string[]; field?: string; open?: string },
    core: string,
) {
    const id = input.target.replace(/\[(\d+)\]/g, ":$1");
    const fieldId = input.field ?? `${id}_input`;
    // A field in a closed `<details>` (a collapsible section or aside)
    // takes no focus: open it, as a reader would, before timing a key.
    // A field in a closed aside that draws its contents only once opened
    // is not on the page at all: the key names the aside (`open`, its
    // title), whose toggle both viewers draw as a collapsed button.
    const opened = await page.evaluate(
        ({ id, fieldId, open }) => {
            let n = 0;
            if (open) {
                for (const b of document.querySelectorAll<HTMLElement>(
                    'button[aria-expanded="false"]',
                )) {
                    // "<title> (click to open)" in both viewers.
                    if (b.textContent?.trim().startsWith(open)) {
                        b.click();
                        n++;
                    }
                }
            }
            const field =
                document.getElementById(fieldId) ??
                document.getElementById(id)?.querySelector("textarea, input");
            for (let e = field?.parentElement; e; e = e.parentElement) {
                if (e instanceof HTMLDetailsElement && !e.open) {
                    e.querySelector<HTMLElement>(":scope > summary")?.click();
                    n++;
                }
            }
            return n;
        },
        { id, fieldId, open: input.open },
    );
    if (opened) await page.waitForTimeout(KEY_QUIET_MS);
    const found = await page.evaluate(
        ({ id, fieldId, quiet }) => {
            const w = window as any;
            const field =
                document.getElementById(fieldId) ??
                document.getElementById(id)?.querySelector("textarea, input");
            if (!(field instanceof HTMLElement)) return false;
            field.scrollIntoView({ block: "center" });
            field.focus();
            const k = (w.__keys = {
                down: 0,
                changes: 0,
                seen: 0,
                echo: null as number | null,
                last: null as number | null,
                lastChange: 0,
                value: (field as HTMLInputElement).value,
                quiet,
            });
            const blink = (m: MutationRecord) =>
                m.type === "attributes" &&
                m.target instanceof Element &&
                m.target.classList.contains("mq-cursor");
            new MutationObserver((ms) => {
                if (ms.some((m) => !blink(m))) {
                    k.changes++;
                    k.lastChange = performance.now();
                }
            }).observe(document.body, {
                subtree: true,
                childList: true,
                characterData: true,
                attributes: true,
            });
            document.addEventListener(
                "keydown",
                () => {
                    k.down = performance.now();
                    k.echo = k.last = null;
                },
                true,
            );
            const poll = (t: number) => {
                const v = (field as HTMLInputElement).value;
                if (v !== k.value) {
                    k.value = v;
                    k.changes++;
                    k.lastChange = performance.now();
                }
                if (k.changes !== k.seen) {
                    k.seen = k.changes;
                    if (k.down) {
                        k.echo ??= t - k.down;
                        k.last = t - k.down;
                    }
                }
                requestAnimationFrame(poll);
            };
            requestAnimationFrame(poll);
            return true;
        },
        { id, fieldId, quiet: KEY_QUIET_MS },
    );
    if (!found) throw new Error(`cannot locate the field of ${input.target}`);
    /** Resolves once the page has been quiet for the window, with the key's times. */
    const settled = () =>
        page.evaluate(
            ({ max }) =>
                new Promise<{ echo: number | null; settle: number | null }>(
                    (ok) => {
                        const k = (window as any).__keys;
                        const check = () => {
                            const now = performance.now();
                            if (
                                (now - Math.max(k.lastChange, k.down) >=
                                    k.quiet &&
                                    k.seen === k.changes) ||
                                now - k.down > max
                            )
                                ok({ echo: k.echo, settle: k.last });
                            else setTimeout(check, 20);
                        };
                        check();
                    },
                ),
            { max: KEY_MAX_MS },
        );
    const out: Record<string, { echo: number[]; settle: number[] }> = {};
    // For a core whose adapter splits each tick (`BREAKDOWN`), the ticks
    // each kind of key made, so a slow key says where its time went.
    const split = BREAKDOWN.has(core);
    const parts: Record<string, Record<string, number>[]> = {};
    for (let r = 0; r < KEY_ROUNDS; r++) {
        for (const key of input.keys) {
            if (split)
                await page.evaluate(() =>
                    (window as any).__bench.clearSamples(),
                );
            await page.keyboard.press(key);
            const t = await settled();
            const label = key === "Enter" ? "Enter" : "char";
            out[label] ??= { echo: [], settle: [] };
            if (t.echo != null) out[label].echo.push(t.echo);
            if (t.settle != null) out[label].settle.push(t.settle);
            if (split)
                (parts[label] ??= []).push(
                    ...(await page.evaluate(() =>
                        (window as any).__bench.breakdown(),
                    )),
                );
        }
    }
    return Object.entries(out).map(([key, v]) => ({
        target: input.target,
        key,
        presses:
            KEY_ROUNDS *
            input.keys.filter((k) => (k === "Enter") === (key === "Enter"))
                .length,
        echo: quantiles(v.echo),
        settle: quantiles(v.settle),
        ...(split
            ? {
                  ticks: parts[key]?.length ?? 0,
                  breakdown: Object.fromEntries(
                      BREAKDOWN_PARTS.map((part) => [
                          part,
                          quantiles((parts[key] ?? []).map((s) => s[part])),
                      ]),
                  ),
              }
            : {}),
    }));
}

/**
 * `BENCH_NPM_MIRROR=<dir>`: a page's requests to jsDelivr's npm CDN
 * (`https://cdn.jsdelivr.net/npm/<package>@<version>/<file>`, MathJax and
 * its font) are answered from `<dir>/<package>@<version>/<file>`, each
 * package's npm tarball unpacked there, for a machine whose network does
 * not reach the CDN; a file the mirror lacks fails as the CDN would. The
 * run's notes should say so: the files are served without the network's
 * latency.
 */
const NPM_MIRROR = process.env.BENCH_NPM_MIRROR;
const CONTENT_TYPES: Record<string, string> = {
    js: "text/javascript",
    json: "application/json",
    css: "text/css",
    woff: "font/woff",
    woff2: "font/woff2",
};
async function mirrorNpm(page: Page) {
    if (!NPM_MIRROR) return;
    await page.route("https://cdn.jsdelivr.net/npm/**", (route) => {
        const path = new URL(route.request().url()).pathname.slice(
            "/npm/".length,
        );
        const file = resolve(NPM_MIRROR, decodeURIComponent(path));
        if (!file.startsWith(resolve(NPM_MIRROR)) || !existsSync(file))
            return route.fulfill({ status: 404 });
        return route.fulfill({
            body: readFileSync(file),
            contentType:
                CONTENT_TYPES[file.split(".").pop() ?? ""] ??
                "application/octet-stream",
        });
    });
}

for (const m of FIXTURES) {
    for (const core of CORES) {
        test(`${m.name} [${core}]`, async ({ page }) => {
            await mirrorNpm(page);
            await page.addInitScript(watchChanges);
            test.setTimeout(LOAD_MS + LOCATE_MS + 3 * STAGE_MS + 60_000);
            const record: any = { core, fixture: m.name, status: "ok" };
            let stage = "page";
            page.on("pageerror", (e) => {
                record.page_error ??= String(e.message).slice(0, 300);
            });
            try {
                await deadline(page.goto(PAGE[core]), STAGE_MS);
                if (adapters[core]) await page.evaluate(adapters[core]);
                stage = "load";
                // A load-only document (`steps: []`) waits for the
                // document, and its load is all that is measured.
                const first = m.steps[0] ?? { action: "none", target: "" };
                // What "rendered" means for this fixture: its drag target's
                // board, or the element of its first step's target (name
                // paths become ids with `[i]` as `:i`). A target drawn in a
                // graph (`"in_graph": true`) has no element of its own in the
                // JS viewer, which waits for the board instead (`inGraph`).
                // A fixture whose first target is not drawn at load (inside
                // a closed aside) names an element that is (`load_wait`).
                const waitFor =
                    typeof m.load_wait === "string"
                        ? { id: m.load_wait }
                        : first.action === "none"
                          ? {}
                          : first.action === "movePoint"
                            ? { board: true }
                            : {
                                  id: first.target.replace(/\[(\d+)\]/g, ":$1"),
                                  inGraph: m.in_graph === true,
                              };
                record.load_ms = await deadline(
                    page.evaluate(
                        ({ text, waitFor }) =>
                            (window as any).__bench.load(text, waitFor),
                        { text: fixtureText(m), waitFor },
                    ),
                    LOAD_MS,
                );
                stage = "settle";
                record.settled_ms = await deadline(settledLoad(page), LOAD_MS);
                // How much the page drew: a page that drew next to
                // nothing is not a fast one (`dom_nodes`, leaving out an
                // empty SVG `<g>`: a JSXGraph board makes one for each
                // layer it might draw in, 100 in the JS viewer's boards
                // and 20 in the prototype's, so they count the board's
                // setup, not what it drew), and an error
                // box is a gap, not a drawing (`error_boxes`): the
                // prototype's `.dast-error`, and the JS viewer's box, an
                // unclassed `<div>` that opens with a bold "Error"
                // (packages/doenetml-legacy/src/Viewer/renderers/_error.tsx).
                Object.assign(
                    record,
                    await page.evaluate(() => ({
                        dom_nodes: [
                            ...document.body.querySelectorAll("*"),
                        ].filter(
                            (e) =>
                                !(
                                    e.localName === "g" &&
                                    e.childElementCount === 0
                                ),
                        ).length,
                        error_boxes:
                            document.querySelectorAll(".dast-error").length +
                            [
                                ...document.querySelectorAll(
                                    "div > b:first-child",
                                ),
                            ].filter(
                                (b) =>
                                    b.textContent === "Error" &&
                                    b.parentElement!.textContent!.startsWith(
                                        "Error:",
                                    ),
                            ).length,
                    })),
                );
                if (core === "cells-prototype")
                    record.load_breakdown = await page.evaluate(() =>
                        (window as any).__bench.loadBreakdown(),
                    );
                // Where the dragged point is on screen, for a drag.
                let at: [number, number] | null = null;
                if (first.action === "movePoint") {
                    stage = "locate";
                    at = await deadline(
                        page.evaluate(
                            async ({ n, start }) =>
                                (window as any).__bench.locate(n, start),
                            { n: first.target, start: m.start },
                        ),
                        LOCATE_MS,
                    );
                    if (!at) throw new Error(`cannot locate ${first.target}`);
                    if (m.watch) {
                        const w = await deadline(
                            page.evaluate(
                                async ({ name, start }) =>
                                    (window as any).__bench.locate(name, start),
                                m.watch,
                            ),
                            LOCATE_MS,
                        );
                        if (!w)
                            throw new Error(`cannot locate ${m.watch.name}`);
                    }
                }
                stage = "tick";
                // The action's ticks alone: not the load's.
                if (BREAKDOWN.has(core))
                    await page.evaluate(() =>
                        (window as any).__bench.clearSamples(),
                    );
                if (at) {
                    const d = await deadline(
                        drag(page, first.target, at, m.watch?.name),
                        STAGE_MS,
                    );
                    record.drag = {
                        moves: d.moves,
                        frames: d.frames,
                        latency: quantiles(d.latencies),
                        fps: (d.ticks / d.span_ms) * 1000,
                        frame_gap: quantiles(d.gaps),
                    };
                    if (d.watch)
                        record.drag.watch = {
                            name: m.watch.name,
                            frames: d.watch.frames,
                            per_s: (d.watch.frames / d.span_ms) * 1000,
                            latency: quantiles(d.watch.latencies),
                        };
                } else if (m.steps.length) {
                    const r = await deadline(
                        actRounds(page, m.steps, ROUNDS),
                        STAGE_MS,
                    );
                    record.steps = Object.entries(r).map(([label, v]) => ({
                        label,
                        frame: quantiles(v.frame),
                        paint: quantiles(v.paint),
                    }));
                }
                if (BREAKDOWN.has(core) && m.steps.length)
                    record.breakdown = await breakdown(page);
                // Real keystrokes into the manifest's inputs, after the
                // action, so its ticks are not mixed with theirs.
                if (m.keys?.length) {
                    stage = "keys";
                    record.keys = [];
                    for (const input of m.keys)
                        record.keys.push(
                            ...(await deadline(
                                typeKeys(page, input, core),
                                LOCATE_MS,
                            )),
                        );
                }
            } catch (e: any) {
                record.status =
                    e.message === "timeout"
                        ? "timeout"
                        : /unsupported|did not resolve|cannot locate/.test(
                                e.message,
                            )
                          ? "unsupported"
                          : "error";
                record.stage = stage;
                if (record.status !== "timeout")
                    record.message = String(e.message).slice(0, 500);
            }
            appendRecord(out, record);
            const brief =
                record.status === "ok"
                    ? `load ${record.load_ms.toFixed(0)} ms, settled ${record.settled_ms.toFixed(0)} ms` +
                      (record.drag
                          ? `, drag ${record.drag.latency.p50_ms?.toFixed(1)} ms (${record.drag.frames} frames / ${record.drag.moves} moves), ${record.drag.fps.toFixed(0)} fps` +
                            (record.drag.watch
                                ? `, ${record.drag.watch.name} ${record.drag.watch.latency.p50_ms?.toFixed(1)} ms (${record.drag.watch.per_s.toFixed(1)}/s)`
                                : "")
                          : "") +
                      (record.steps
                          ? `, ${record.steps.map((s: any) => `${s.label} ${s.frame.p50_ms?.toFixed(1)} ms`).join(", ")}`
                          : "") +
                      (record.keys
                          ? `, ${record.keys.map((k: any) => `${k.target} ${k.key} ${k.echo.p50_ms?.toFixed(1)}/${k.settle.p50_ms?.toFixed(1)} ms`).join(", ")}`
                          : "")
                    : `${record.status} at ${record.stage}${record.message ? `: ${record.message}` : ""}`;
            console.log(`${m.name.padEnd(20)} ${core.padEnd(10)} ${brief}`);
        });
    }
}
