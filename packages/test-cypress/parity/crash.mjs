/**
 * Crash scan: renders documents in the prototype viewer alone and lists
 * those that look like a crash, rather than comparing viewers. Not run in
 * CI. See README.md ("Crash scan").
 *
 *   node parity/crash.mjs [--interact] [--harsh] [--sources docs,spec,cypress]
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
        harsh: false,
        sources: ["docs", "spec", "cypress"],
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
        else if (a === "--harsh") o.harsh = true;
        else if (a === "--fixtures") o.fixtures = true;
        else if (a === "--sources")
            o.sources = v()
                .split(",")
                .filter((s) => s !== "none");
        else if (a === "--sample") o.sample = Number(v());
        else if (a === "--seed") o.seed = Number(v());
        else if (a === "--only") o.only = v();
        else if (a === "--jobs") o.jobs = Number(v());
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
            }
        }),
    );
    page.on("dialog", (d) => d.dismiss().catch(() => {}));
    const D = ".doenet-document";
    try {
        await page.goto(base, { waitUntil: "load" });
        await page.waitForSelector("#root > div", {
            timeout: 20000,
            state: "attached",
        });
        await page.evaluate(
            (doenetML) =>
                window.postMessage({ doenetML, usePrototype: true }, "*"),
            doc.doenetML,
        );
        await page.waitForSelector(`${D}, .doenet-load-failed`, {
            timeout: 20000,
            state: "attached",
        });
        if (await page.$(".doenet-load-failed")) {
            note("loadfailed", await page.textContent(".doenet-load-failed"));
            return { issues, steps };
        }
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
            await all(
                "input[type=text]:not([readonly]):not([role=combobox]), textarea:not(.mq-textarea textarea)",
            )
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
        return { issues, steps, blank };
    } catch (e) {
        note("failed", e.message.split("\n")[0]);
    } finally {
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
    let docs = collectCorpus({ sources: opts.sources });
    if (opts.interact) docs = docs.filter((d) => INTERACTIVE.test(d.doenetML));
    docs = sampleCorpus(docs, opts.sample, opts.seed);
    if (opts.fixtures) docs.push(...FIXTURES);
    if (opts.only) {
        docs = docs.filter(
            (d) => d.key.includes(opts.only) || d.origin.includes(opts.only),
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
                } = await scanOne(context, base, doc, opts);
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
            { documents: docs.length, actions: counts, flagged, blank },
            null,
            1,
        ),
    );
    console.log(
        `Crash scan: ${docs.length} documents, ${flagged.length} flagged, ${blank.length} blank` +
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
