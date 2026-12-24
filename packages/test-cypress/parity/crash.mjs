/**
 * Crash scan: renders documents in the prototype viewer alone and lists
 * those that look like a crash, rather than comparing viewers. Not run in
 * CI. See README.md ("Crash scan").
 *
 *   node parity/crash.mjs [--interact] [--harsh] [--roundtrip] [--unentered]
 *       [--local] [--sources docs,spec,cypress] [--dir DIR]
 *       [--sample N] [--seed S] [--only TEXT] [--fixtures] [--jobs J]
 *       [--url URL] [--dist DIR] [--out FILE]
 *
 * A document is flagged when it does not load within 20 s (or shows the
 * prototype's "could not load" pane), logs an uncaught page error, logs an
 * error from a renderer's error boundary, or logs a panic or a wasm
 * `unreachable` in the page or the worker. A document that draws nothing is
 * listed apart (`blank`), not flagged. With
 * `--interact`, the loaded document is then acted on: it types into each
 * text input and MathQuill field and presses Enter, toggles each checkbox,
 * clicks each radio, opens each dropdown (an inline `<choiceInput>`) and
 * picks a choice, steps each slider, drags each graph point, and clicks
 * each button. Any of the above, an action failing other than for being
 * hidden or covered, the page not answering within 8 s, or the document
 * disappearing is flagged, with the step it followed.
 *
 * `--roundtrip` (every document, not only interactive ones) then checks
 * that saved state reloads to the same document: it keeps the state the
 * page reports, as a host does, loads the document in a fresh page with it
 * as `initialState`, and flags any difference in what is drawn or in a
 * control's value, and a state that does not load. A page that changes
 * by itself (an animation) is listed apart (`unstable`). `--recheck FILE`
 * scans only the documents an earlier result flagged. `--shard k/n` scans
 * every n-th document, from the k-th, so a long scan can run in parts. `--unentered` also
 * types into each field last, with no Enter or blur. `--local` keeps the
 * state in IndexedDB (`allowLocalState`) instead of through the host.
 */
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { collectCorpus, sampleCorpus } from "./corpus.mjs";
import { openBrowser } from "./render.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const PKG = path.resolve(here, "..");

function parseArgs(argv) {
    const o = {
        interact: false,
        roundtrip: false,
        unentered: false,
        local: false,
        recheck: null,
        shard: null,
        harsh: false,
        sources: ["docs", "spec", "cypress"],
        dirs: [],
        sample: 0,
        seed: 1,
        only: null,
        fixtures: false,
        jobs: 3,
        url: null,
        dist: null,
        out: path.join(here, "out-crash/crash.json"),
    };
    for (let i = 0; i < argv.length; i++) {
        const a = argv[i];
        const v = () => argv[++i];
        if (a === "--interact") o.interact = true;
        else if (a === "--roundtrip") o.roundtrip = o.interact = true;
        else if (a === "--unentered")
            o.unentered = o.roundtrip = o.interact = true;
        else if (a === "--local") o.local = true;
        else if (a === "--harsh") o.harsh = true;
        else if (a === "--fixtures") o.fixtures = true;
        else if (a === "--sources")
            o.sources = v()
                .split(",")
                .filter((s) => s !== "none");
        else if (a === "--dir") o.dirs.push(v());
        else if (a === "--sample") o.sample = Number(v());
        else if (a === "--seed") o.seed = Number(v());
        else if (a === "--only") o.only = v();
        else if (a === "--recheck") o.recheck = v();
        else if (a === "--shard") {
            const [k, n] = v().split("/").map(Number);
            if (!(n >= 1 && k >= 1 && k <= n)) {
                throw new Error("--shard takes k/n, with 1 <= k <= n");
            }
            o.shard = { k, n };
        } else if (a === "--jobs") o.jobs = Number(v());
        else if (a === "--url") o.url = v();
        else if (a === "--dist") o.dist = path.resolve(v());
        else if (a === "--out") o.out = path.resolve(v());
        else throw Error(`unknown argument ${a}`);
    }
    return o;
}

/** Documents an interaction scan is worth running on. */
const INTERACTIVE =
    /<(mathInput|textInput|booleanInput|choiceInput|graph|slider|answer|button|callAction|updateValue|matrixInput|triggerSet)\b/i;

/** Small documents for the paths the corpus rarely reaches. */
const FIXTURES = [
    // What a round trip must keep: an answer typed, and one typed and
    // left (--unentered), in each kind of field.
    {
        origin: "fixture:roundtrip-mathInput-answer",
        doenetML: `<answer name="a"><mathInput name="n"/><award><when>$n=1</when></award></answer><p>$n $a.creditAchieved</p>`,
    },
    {
        origin: "fixture:roundtrip-textInput-answer",
        doenetML: `<answer name="a"><textInput name="t"/><award><when>$t=hello</when></award></answer><p>$t $a.creditAchieved</p>`,
    },
    {
        origin: "fixture:inline-choiceInput",
        doenetML: `<p>Pick: <choiceInput inline name="c"><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput> $c</p>`,
    },
    {
        origin: "fixture:inline-choiceInput-multiple",
        doenetML: `<p>Pick: <choiceInput inline selectMultiple name="c"><choice>a</choice><choice><m>x^2</m></choice><choice>c</choice></choiceInput> $c</p>`,
    },
    {
        origin: "fixture:inline-choiceInput-answer",
        doenetML: `<answer name="a"><choiceInput inline shuffleOrder><choice credit="1">yes</choice><choice>no</choice></choiceInput></answer><p>$a.creditAchieved</p>`,
    },
    {
        origin: "fixture:inline-choiceInput-in-graph-label",
        doenetML: `<choiceInput inline name="c"><choice>1</choice><choice>2</choice></choiceInput><graph><point>($c, 1)</point></graph>`,
    },
].map((d, i) => ({ source: "fixture", key: `fixture-${i}`, ...d }));

const NOISE =
    /Failed to load resource|Download the React DevTools|net::ERR_|wrapped in act\(/;
const CRASH = /renderer failed|could not be shown|panic|unreachable/i;
/** An action that could not be done, rather than one that broke something. */
const SKIPPED =
    /timeout|not visible|detached|intercepts pointer|outside of the viewport|not enabled|Element is not/i;

function withTimeout(p, ms) {
    return Promise.race([
        p,
        new Promise((_, rej) =>
            setTimeout(() => rej(new Error("timeout")), ms),
        ),
    ]);
}

const extractSource = fs.readFileSync(
    new URL("./extract.js", import.meta.url),
    "utf8",
);

/**
 * What the reader sees of the document, for a round trip: the drawn
 * elements as `extract.js` lists them (tag, classes, role, `aria-*`, own
 * text; no boxes or styles), and the state of each control, which
 * `extract.js` does not read: a field's value, a box's checked state, a
 * dropdown's choice, a MathQuill field's LaTeX.
 */
async function snapshot(page) {
    // Math still being typeset shows its LaTeX: wait for it (4 s at most).
    await page
        .waitForFunction(
            () =>
                !/\\\(|\\\[/.test(
                    document.querySelector(".doenet-document")?.innerText ?? "",
                ),
            null,
            { timeout: 4000 },
        )
        .catch(() => {});
    const { nodes } = await page.evaluate(
        `(${extractSource.replace(/^[\s\S]*?(function extractDocument)/, "$1")})(${JSON.stringify({ unwrapComposites: false })})`,
    );
    const controls = await page.evaluate(() => {
        const D = document.querySelector(".doenet-document");
        if (!D) return [];
        const out = [];
        // An id React's `useId` made differs from one load to the next,
        // as does an opaque id the cells core gives a component that
        // hides its authored order (`_oid_`, keyed by the host's entropy:
        // a matching's selects, CORE-REQUESTS row 64), and the `_id_<n>`
        // of a component with no name, `n` its element id, which counts
        // the components made so far (a matrix input's cells, made as it
        // grows, are made at the load after a reload): such a control is
        // named by its place instead.
        const stable = (id) =>
            id && !/^_r_|^:r|^«r|^_oid_|^_id_\d/.test(id) ? id : null;
        let place = 0;
        const name = (el) =>
            stable(el.id) ||
            stable(el.closest("[id]")?.id) ||
            `${el.tagName.toLowerCase()}#${place++}`;
        for (const el of D.querySelectorAll("input, textarea, select")) {
            if (el.closest(".mq-editable-field")) continue;
            const v =
                el.type === "checkbox" || el.type === "radio"
                    ? String(el.checked)
                    : el.value;
            out.push(`${name(el)}=${v}`);
        }
        for (const el of D.querySelectorAll(".mq-editable-field")) {
            out.push(
                `${name(el)}=${el.querySelector(".mq-root-block")?.textContent ?? ""}`,
            );
        }
        for (const el of D.querySelectorAll(
            "[class*=singleValue], [class*=multiValue]",
        )) {
            out.push(`${name(el)}~${el.textContent}`);
        }
        return out;
    });
    // A board draws the tick labels a pan brings in after the others, and
    // a fresh one in order, and can keep a label twice where a fresh
    // board draws it once: each run of a board's labels is compared as a
    // set.
    const lines = viewerOnly(nodes).map(
        (n) => `${"  ".repeat(n.d)}${n.sig}|${n.text ?? ""}`,
    );
    const out = [];
    for (let i = 0; i < lines.length;) {
        let j = i;
        while (j < lines.length && lines[j].includes("jxg-label")) j++;
        if (j > i) {
            out.push(...[...new Set(lines.slice(i, j))].sort());
            i = j;
        } else {
            out.push(lines[i++]);
        }
    }
    return { nodes: out, controls };
}

/**
 * The drawn elements less what the viewer keeps for itself, which no saved
 * state holds and a reload rightly starts afresh (SAVING-2.1 restores the
 * reader's work and what a hint or a solution showed, not the viewer's
 * own state):
 * - whether a description's disclosure is open, and its open content
 *   (description: "each place a description is drawn opens and closes on
 *   its own, as the reader's viewer keeps it: the core has no state for
 *   it");
 * - which tab of the diagnostics panel is shown, and its content, the
 *   viewer's panel about the document (the diagnostics themselves are
 *   restored, DIAGNOSTICS-2.6, and are compared where they are drawn);
 * - the class names CodeMirror generates for its styles (`ͼ1z`), which
 *   follow its focus and theme, not the code typed;
 * - what a screen-reader-only live region last announced (a matching's
 *   "All matches cleared."): an announcement of a change the reader just
 *   made, not the reader's work, which a reload has nothing to announce
 *   about. The region itself is compared, and anything a live region shows
 *   on screen.
 */
function viewerOnly(nodes) {
    const out = [];
    let skipBelow = -1;
    for (const n of nodes) {
        if (skipBelow >= 0 && n.d > skipBelow) continue;
        skipBelow = -1;
        if (
            /(^|\.)(description-popover|diagnostic-panel)([.\[]|$)/.test(n.sig)
        ) {
            skipBelow = n.d;
            continue;
        }
        // A screen-reader-only announcement: the region, not what it said.
        if (/visually-hidden/.test(n.sig) && /aria-live=/.test(n.sig)) {
            out.push(n);
            skipBelow = n.d;
            continue;
        }
        let sig = n.sig.replace(/\.ͼ[0-9a-z]+/g, "");
        if (/description-popover-button/.test(sig)) {
            sig = sig.replace(/ ?aria-expanded=(true|false)/, "");
        }
        // The diagnostics panel's tab buttons: which is selected.
        if (/diagnostic-tab-trigger/.test(sig)) {
            sig = sig
                .replace(/ ?aria-selected=(true|false)/, "")
                .replace(/ ?tabindex=-?\d+/, "");
        }
        out.push({ ...n, sig });
    }
    return out;
}

/** Where two snapshots first differ, or null when they match. */
function snapshotDiff(before, after) {
    const out = [];
    for (const key of ["controls", "nodes"]) {
        const a = before[key];
        const b = after[key];
        if (a.length === b.length && a.every((x, i) => x === b[i])) continue;
        let i = 0;
        while (i < a.length && i < b.length && a[i] === b[i]) i++;
        out.push(
            `${key} differ at ${i} of ${a.length}/${b.length}: ` +
                `before ${JSON.stringify(a.slice(i, i + 2))} ` +
                `after ${JSON.stringify(b.slice(i, i + 2))}`,
        );
    }
    return out.length ? out.join("; ") : null;
}

/**
 * Save and load state for a round trip, starting from none. As a host
 * does (the default): the page reports its state with
 * `SPLICE.reportScoreAndState`, kept here, and the next load gets it back
 * as `initialState`. With `local`, the worker keeps it in IndexedDB
 * itself (`allowLocalState`), where every document shares the attempt's
 * key. Off again with `on` false.
 */
async function useSavedState(page, base, on, local) {
    await page.goto(base, { waitUntil: "load" });
    await page.evaluate(
        async ([on, local]) => {
            const s = JSON.parse(localStorage.getItem("test settings") ?? "{}");
            s.allowSaveState = on && !local;
            s.allowLoadState = on && !local;
            s.allowLocalState = on && local;
            localStorage.setItem("test settings", JSON.stringify(s));
            await new Promise((res) => {
                const r = indexedDB.deleteDatabase("keyval-store");
                r.onsuccess = r.onerror = r.onblocked = () => res();
            });
        },
        [on, local],
    );
}

/** Keep the latest state the page reports, as `window.__savedState`. */
const KEEP_REPORTED_STATE = () =>
    window.addEventListener("message", (e) => {
        if (e.data?.subject === "SPLICE.reportScoreAndState") {
            window.__savedState = e.data.state;
        }
    });

/**
 * The state the host holds once the page has reported what it holds
 * back (`SPLICE.flushState`), or null when nothing was reported.
 */
async function flushedState(page) {
    return page.evaluate(
        () =>
            new Promise((res) => {
                const id = `flush-${Math.random()}`;
                const done = () => res(window.__savedState ?? null);
                const timer = setTimeout(done, 4000);
                window.addEventListener("message", (e) => {
                    if (
                        e.data?.subject === "SPLICE.flushState.response" &&
                        e.data.message_id === id
                    ) {
                        clearTimeout(timer);
                        // The report goes out before the response; let it land.
                        setTimeout(done, 50);
                    }
                });
                window.postMessage(
                    { subject: "SPLICE.flushState", message_id: id },
                    "*",
                );
            }),
    );
}

async function scanOne(context, base, doc, opts) {
    const page = await context.newPage();
    const issues = [];
    const steps = [];
    const note = (kind, text) =>
        issues.push({
            kind,
            step: steps.at(-1) ?? "load",
            text: String(text).slice(0, 400),
        });
    const listen = (page) => {
        page.on("pageerror", (e) => note("pageerror", e.message));
        page.on("console", (m) => {
            const t = m.text();
            if ((m.type() === "error" || CRASH.test(t)) && !NOISE.test(t)) {
                note("console", t);
            }
        });
        page.on("worker", (w) =>
            w.on("console", (m) => {
                if (m.type() === "error" || CRASH.test(m.text())) {
                    note("worker", m.text());
                } else if (/did not restore the saved state/.test(m.text())) {
                    note("notrestored", m.text());
                }
            }),
        );
        page.on("dialog", (d) => d.dismiss().catch(() => {}));
    };
    listen(page);
    const D = ".doenet-document";
    // A text field: the prototype's has no `type`.
    const TEXT =
        ":is(input:not([type]), input[type=text]):not([readonly]):not([role=combobox])";
    /** Load the document in `page`; whether it loaded. */
    const open = async (page, initialState) => {
        await page.goto(base, { waitUntil: "load" });
        await page.waitForSelector("#root > div", {
            timeout: 20000,
            state: "attached",
        });
        await page.evaluate(
            ([doenetML, initialState]) =>
                window.postMessage(
                    {
                        doenetML,
                        usePrototype: true,
                        ...(initialState ? { initialState } : {}),
                    },
                    "*",
                ),
            [doc.doenetML, initialState],
        );
        await page.waitForSelector(`${D}, .doenet-load-failed`, {
            timeout: 20000,
            state: "attached",
        });
        if (await page.$(".doenet-load-failed")) {
            note("loadfailed", await page.textContent(".doenet-load-failed"));
            return false;
        }
        return true;
    };
    try {
        if (opts.roundtrip) {
            await useSavedState(page, base, true, opts.local);
            await page.addInitScript(KEEP_REPORTED_STATE);
        }
        if (!(await open(page))) return { issues, steps };
        await page.waitForTimeout(700);
        const blank = await page.evaluate(
            (D) =>
                !document.querySelector(D)?.innerText.trim() &&
                !document.querySelector(
                    `${D} svg, ${D} img, ${D} canvas, ${D} input`,
                ),
            D,
        );
        if (!opts.interact) return { issues, steps, blank };

        const act = async (label, fn) => {
            steps.push(label);
            try {
                await withTimeout(fn(), 6000);
            } catch (e) {
                if (!SKIPPED.test(e.message)) {
                    note("action", `${label}: ${e.message.split("\n")[0]}`);
                }
            }
            await page.waitForTimeout(150);
        };
        const all = async (sel, n = 6) =>
            (await page.$$(`${D} ${sel}`)).slice(0, n);
        const typed = opts.harsh
            ? [")(<p>&\\frac{1/0^", "((1/0)^", "\\sqrt]],"]
            : ["x+1", "2x^2", "/3"];

        for (const [i, el] of (
            await all(`${TEXT}, textarea:not(.mq-textarea textarea)`)
        ).entries()) {
            await act(`text#${i}`, async () => {
                await el.click({ timeout: 2000 });
                await page.keyboard.type(typed[0], { delay: 10 });
                await page.keyboard.press("Enter");
            });
        }
        for (const [i, el] of (await all(".mq-editable-field")).entries()) {
            await act(`math#${i}`, async () => {
                await el.click({ timeout: 2000 });
                await page.keyboard.type(typed[1], { delay: 10 });
                await page.keyboard.press("ArrowRight");
                await page.keyboard.type(typed[2], { delay: 10 });
                await page.keyboard.press("Enter");
            });
        }
        for (const [i, el] of (await all("input[type=checkbox]")).entries()) {
            await act(`check#${i}`, () =>
                el.click({ timeout: 2000, force: true }),
            );
        }
        for (const [i, el] of (await all("input[type=radio]")).entries()) {
            await act(`radio#${i}`, () =>
                el.click({ timeout: 2000, force: true }),
            );
        }
        for (const [i, el] of (
            await all("input[role=combobox], select")
        ).entries()) {
            await act(`dropdown#${i}`, async () => {
                if ((await el.evaluate((e) => e.tagName)) === "SELECT") {
                    const values = await el.evaluate((s) =>
                        [...s.options]
                            .filter((o) => !o.disabled)
                            .map((o) => o.value),
                    );
                    if (values.length) {
                        await el.selectOption(values.at(-1), {
                            timeout: 2000,
                        });
                    }
                    return;
                }
                await el.focus();
                await page.keyboard.press("ArrowDown");
                await page.keyboard.press("ArrowDown");
                await page.keyboard.press("Enter");
                await page.keyboard.press("Escape");
            });
        }
        for (const [i, el] of (
            await all("input[type=range], [role=slider]")
        ).entries()) {
            await act(`slider#${i}`, async () => {
                await el.focus();
                await page.keyboard.press("ArrowRight");
                await page.keyboard.press("ArrowRight");
            });
        }
        for (const [i, el] of (await all(".jxgbox ellipse", 8)).entries()) {
            await act(`drag#${i}`, async () => {
                const b = await el.boundingBox();
                if (!b) return;
                const x = b.x + b.width / 2;
                const y = b.y + b.height / 2;
                await page.mouse.move(x, y);
                await page.mouse.down();
                await page.mouse.move(x + 12, y - 9, { steps: 4 });
                await page.mouse.up();
            });
        }
        for (const [i, el] of (await all("button", 10)).entries()) {
            await act(`button#${i}`, () => el.click({ timeout: 2000 }));
        }
        if (opts.unentered) {
            // Typed, then left: no Enter and no blur, as when a reader
            // closes the tab. The edit is the state to keep.
            for (const [i, el] of (
                await all(
                    `${TEXT}, textarea:not(.mq-textarea textarea), .mq-editable-field`,
                )
            ).entries()) {
                await act(`unentered#${i}`, async () => {
                    await el.click({ timeout: 2000 });
                    await page.keyboard.press("End");
                    await page.keyboard.type("5", { delay: 10 });
                });
            }
        }
        steps.push("settle");
        await page.waitForTimeout(1000);
        const alive = await withTimeout(
            page.evaluate((D) => !!document.querySelector(D), D),
            8000,
        ).catch(() => "hung");
        if (alive === "hung") {
            note("hung", "the page did not answer within 8 s");
        } else if (!alive) {
            note(
                "gone",
                (await page.$(".doenet-load-failed"))
                    ? await page.textContent(".doenet-load-failed")
                    : "the document disappeared",
            );
        }
        if (opts.roundtrip && alive === true) {
            // The state as the worker keeps it, a second after the last
            // change; then the document again, in a fresh page, from it.
            let state = null;
            if (opts.local) {
                // The worker keeps its state a second after the last change.
                await page.waitForTimeout(2200);
            } else {
                state = await flushedState(page);
                // None is fine where nothing changed: the reload then
                // starts afresh, and a difference shows below.
            }
            // Then the page as a reload should draw it: with nothing being
            // edited, and an edit not entered entered (SAVING-2.4, "an
            // input that isn't being edited shows its edit entered"). The
            // state is already taken, so this changes only what is compared.
            await page.evaluate(() => document.activeElement?.blur?.());
            await page.waitForTimeout(700);
            const before = await snapshot(page);
            // A page that changes by itself (an animation) can't be
            // compared with another: it is listed apart.
            await page.waitForTimeout(1000);
            if (snapshotDiff(before, await snapshot(page))) {
                return { issues, steps, blank, unstable: true };
            }
            const again = await context.newPage();
            listen(again);
            steps.push("restore");
            try {
                if (await open(again, state)) {
                    await again.waitForTimeout(1500);
                    const after = await snapshot(again);
                    const diff = snapshotDiff(before, after);
                    if (diff) note("roundtrip", diff);
                }
            } finally {
                await again.close().catch(() => {});
            }
        }
        return { issues, steps, blank };
    } catch (e) {
        note("failed", e.message.split("\n")[0]);
    } finally {
        if (opts.roundtrip) {
            await useSavedState(page, base, false).catch(() => {});
        }
        await page.close().catch(() => {});
    }
    return { issues, steps };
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

async function main() {
    const opts = parseArgs(process.argv.slice(2));
    let docs = collectCorpus({ sources: opts.sources, dirs: opts.dirs });
    if (opts.interact && !opts.roundtrip) {
        docs = docs.filter((d) => INTERACTIVE.test(d.doenetML));
    }
    docs = sampleCorpus(docs, opts.sample, opts.seed);
    if (opts.fixtures) docs.push(...FIXTURES);
    if (opts.recheck) {
        // By the document's key (a hash of its text), which outlasts an
        // edit that moves its line, or else by its place.
        const earlier = JSON.parse(
            fs.readFileSync(opts.recheck, "utf8"),
        ).flagged;
        const keys = new Set(earlier.map((f) => f.key).filter(Boolean));
        const origins = new Set(earlier.map((f) => f.origin));
        docs = docs.filter((d) => keys.has(d.key) || origins.has(d.origin));
    }
    if (opts.shard) {
        const { k, n } = opts.shard;
        docs = docs.filter((_, i) => i % n === k - 1);
    }
    if (opts.only) {
        docs = docs.filter(
            (d) =>
                (d.key ?? "").includes(opts.only) ||
                d.origin.includes(opts.only),
        );
    }
    const server = opts.url ? null : await startPreview(opts.dist);
    const base = opts.url ?? server.url;
    const { browser, contexts } = await openBrowser(base, opts.jobs);
    fs.mkdirSync(path.dirname(opts.out), { recursive: true });

    const flagged = [];
    // Drew nothing: not a crash by itself (an invalid `<sequence>` draws
    // nothing and says why in a diagnostic), but worth a look.
    const blank = [];
    // Changed by itself between two looks (an animation): not compared.
    const unstable = [];
    const counts = {};
    let next = 0;
    let done = 0;
    await Promise.all(
        contexts.map(async (context) => {
            while (next < docs.length) {
                const doc = docs[next++];
                const {
                    issues,
                    steps,
                    blank: drewNothing,
                    unstable: moving,
                } = await scanOne(context, base, doc, opts);
                if (moving) unstable.push(doc.origin);
                for (const s of steps) {
                    const k = s.split("#")[0];
                    counts[k] = (counts[k] ?? 0) + 1;
                }
                if (drewNothing && !issues.length) blank.push(doc.origin);
                if (issues.length) {
                    flagged.push({ key: doc.key, origin: doc.origin, issues });
                    console.log(
                        `flagged ${doc.origin}: ${issues
                            .map((i) => `${i.kind} (${i.step})`)
                            .join(", ")}`,
                    );
                }
                if (++done % 100 === 0) {
                    console.log(`${done} / ${docs.length}`);
                }
            }
        }),
    );
    delete counts.settle;
    fs.writeFileSync(
        opts.out,
        JSON.stringify(
            {
                documents: docs.length,
                actions: counts,
                flagged,
                blank,
                unstable,
            },
            null,
            1,
        ),
    );
    console.log(
        `Crash scan: ${docs.length} documents, ${flagged.length} flagged, ${blank.length} blank` +
            (opts.roundtrip ? `, ${unstable.length} unstable` : "") +
            (opts.interact ? `; actions ${JSON.stringify(counts)}` : "") +
            `. Written to ${opts.out}.`,
    );
    await browser.close();
    server?.stop();
    process.exitCode = flagged.length ? 1 : 0;
}

main().catch((e) => {
    console.error(e);
    process.exit(2);
});
