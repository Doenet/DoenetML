#!/usr/bin/env node
/**
 * Compares the two cores (`./README.md`): runs `load.run.ts` in `$SHARDS`
 * vitest processes (default 3), each writing a line of JSON per document to
 * `out/raw-<i>.jsonl`, then classifies each document and writes
 * `results.md` (the summary, committed) and `out/differences.jsonl` (every
 * difference, with what each core shows).
 *
 *     node packages/test-cypress/parity/core-compare/run.mjs
 *     node packages/test-cypress/parity/core-compare/run.mjs --classify
 *
 * `--classify` only reclassifies the raw lines of the last run; `--only <regex>`
 * runs again the documents whose key matches, and reclassifies.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const here = import.meta.dirname;
const repo = path.resolve(here, "../../../..");
const outDir = path.join(here, "out");
const shards = Number(process.env.SHARDS ?? 3);

/** How long a document may take on both cores before its shard is
 * stopped and restarted past it (a hang, recorded as one). */
const HANG_MS = Number(process.env.HANG_MS ?? 180_000);

/** How many documents one vitest process loads before the next starts:
 * the cores' memory grows with each document loaded. */
const BATCH = Number(process.env.BATCH ?? 200);

/** Runs shard `i`, from its `from`th document, restarting it past a
 * document that hangs. */
async function runShard(i, from = i) {
    const out = path.join(outDir, `raw-${i}.jsonl`);
    const atFile = `${out}.at`;
    fs.rmSync(atFile, { force: true });
    const child = spawn(
        "npx",
        [
            "vitest",
            "run",
            "--config",
            path.join(here, "vitest.config.ts"),
            "--reporter=dot",
            "load.run",
        ],
        {
            cwd: path.join(repo, "packages/doenetml-worker-javascript"),
            env: {
                ...process.env,
                // A document whose memory runs away fails its process,
                // not the machine's others.
                NODE_OPTIONS: `${process.env.NODE_OPTIONS ?? ""} --max-old-space-size=2500`,
                CORE_COMPARE_SHARD: `${i}/${shards}`,
                CORE_COMPARE_FROM: String(from),
                CORE_COMPARE_OUT: out,
                CORE_COMPARE_BATCH: String(BATCH),
            },
            stdio: ["ignore", "ignore", "inherit"],
            detached: true,
        },
    );
    let last = "";
    let since = Date.now();
    const exited = new Promise((resolve) => child.on("exit", resolve));
    for (;;) {
        const done = await Promise.race([
            exited.then(() => true),
            new Promise((r) => setTimeout(() => r(false), 5000)),
        ]);
        const at = fs.existsSync(atFile) ? fs.readFileSync(atFile, "utf8") : "";
        if (done) {
            if (at.includes('"next"')) return runShard(i, JSON.parse(at).next);
            if (at.includes('"done"') || !at) return;
            // Exited loading a document: a crash of a core, or out of memory.
            const { k, key } = JSON.parse(at);
            console.error(
                `shard ${i}: exited loading ${key}; restarting past it`,
            );
            fs.appendFileSync(
                out,
                JSON.stringify({ key, crashes: true }) + "\n",
            );
            return runShard(i, k + shards);
        }
        if (at !== last) {
            last = at;
            since = Date.now();
        } else if (at && Date.now() - since > HANG_MS) {
            const { k, key } = JSON.parse(at);
            console.error(`shard ${i}: ${key} hangs; restarting past it`);
            process.kill(-child.pid, "SIGKILL");
            await exited;
            fs.appendFileSync(out, JSON.stringify({ key, hangs: true }) + "\n");
            return runShard(i, k + shards);
        }
    }
}

async function run() {
    fs.rmSync(outDir, { recursive: true, force: true });
    fs.mkdirSync(outDir, { recursive: true });
    await Promise.all([...Array(shards).keys()].map((i) => runShard(i)));
}

/** A document that draws at random: what each core shows may differ by
 * the draw alone (set aside). */
const RANDOM =
    /<(select|selectFromSequence|selectPrimeNumbers|selectRandomNumbers|sampleRandomNumbers|sampleMultivariateRandomNumber|samplePrimeNumbers|selectRandomPoint|shuffle|selectByCondition|pretzel|cardSort|matching|parsons|group)\b|shuffleOrder|randomizeOrder|variantDeterminesSeed|<variantControl\b|<lorem\b/;

/** The kinds of what is drawn, as both cores name the same thing: a
 * name the core makes up (`_error`) left out, and the elements each core's
 * renderers draw alike named alike (a section, a problem, … are each the
 * cells core's `division`; a list shown inline its `span`). */
const SECTIONING =
    /^(section|subsection|subsubsection|problem|problems|exercise|exercises|example|examples|theorem|proof|definition|note|remark|question|activity|lemma|corollary|proposition|claim|aside|paragraphs|chapter|conjecture|axiom|principle|fact|insight|algorithm|observation|warning|exploration|investigation|project|introduction|conclusion|objectives|outcomes|task|article|division)$/;
const SAME_RENDERER = { asList: "span", integer: "number", curve: "polyline" };
function kinds(names) {
    const out = new Set();
    for (const k of names ?? []) {
        if (k.startsWith("_")) continue;
        const n = SAME_RENDERER[k] ?? k;
        out.add(SECTIONING.test(n) ? "division" : n);
    }
    return [...out].sort();
}

/** A shown error box: a refusal or an error of a core, set aside. */
const ERROR_BOX = /⟦|⟧/;

/** Writes `out/annotated.jsonl` from the raw lines (`annotate.run.ts`). */
async function annotate() {
    await new Promise((resolve) =>
        spawn(
            "npx",
            [
                "vitest",
                "run",
                "--config",
                path.join(here, "vitest.config.ts"),
                "--reporter=dot",
                "annotate.run",
            ],
            {
                cwd: path.join(repo, "packages/doenetml-worker-javascript"),
                stdio: "inherit",
            },
        ).on("exit", resolve),
    );
}

function classify() {
    const docs = fs
        .readFileSync(path.join(outDir, "annotated.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line));
    docs.sort((a, b) => a.key.localeCompare(b.key));
    const groups = {};
    const differences = [];
    const add = (group, doc, extra = {}) => {
        (groups[group] ??= []).push(doc.key);
        if (group !== "same") {
            differences.push({ group, key: doc.key, ...extra });
        }
    };
    for (const doc of docs) {
        if (doc.hangs || doc.crashes) {
            add(
                doc.hangs ? "hangs (one core or both)" : "crashes the process",
                doc,
            );
            continue;
        }
        const { js, cells } = doc;
        if (js.error || cells.error) {
            add(
                js.error
                    ? cells.error
                        ? "both fail to load"
                        : "js fails to load"
                    : "cells fails to load",
                doc,
                {
                    js: js.error,
                    cells: cells.error,
                },
            );
            continue;
        }
        // The first point at which the two differ, of the points both
        // reached, whitespace aside (`canonicalShows`).
        const at = doc.same.indexOf(false);
        const stepped = js.stepError || cells.stepError;
        if (at >= 0) {
            const a = js.shows[at];
            const b = cells.shows[at];
            const spec = doc.spec?.[at];
            const extra = {
                at: at === 0 ? "load" : `step ${at}`,
                js: a,
                cells: b,
            };
            if (ERROR_BOX.test(a) || ERROR_BOX.test(b))
                add("shows: an error box (set aside)", doc, extra);
            else if (RANDOM.test(doc.doenetML))
                add("shows: draws at random (set aside)", doc, extra);
            else if (spec?.cells === true && spec?.js === false)
                add(
                    "shows: the JavaScript core differs from the case (set aside)",
                    doc,
                    extra,
                );
            else if (spec?.cells === true && spec?.js === true)
                add("shows: both as the case states (set aside)", doc, extra);
            else if (spec?.cells === false)
                add(
                    doc.markers.includes("cells")
                        ? "shows: the cells core differs from the case, marked"
                        : "shows: the cells core differs from the case, not marked",
                    doc,
                    { ...extra, doenetML: doc.doenetML },
                );
            else
                add(
                    doc.key.startsWith("case ")
                        ? "shows differ where the case states nothing"
                        : "shows differ in a docs example",
                    doc,
                    { ...extra, doenetML: doc.doenetML },
                );
        } else if (js.stepError !== cells.stepError && stepped) {
            add("a step fails on one core", doc, {
                js: js.stepError,
                cells: cells.stepError,
            });
        } else if ((js.credit ?? null) !== (cells.credit ?? null)) {
            add(
                RANDOM.test(doc.doenetML)
                    ? "credit: draws at random (set aside)"
                    : "credit differs",
                doc,
                {
                    js: js.credit,
                    cells: cells.credit,
                    doenetML: doc.doenetML,
                },
            );
        } else if (
            JSON.stringify(kinds(js.kinds)) !==
            JSON.stringify(kinds(cells.kinds))
        ) {
            const a = kinds(js.kinds);
            const b = kinds(cells.kinds);
            add("kinds differ (set aside: counted by kind)", doc, {
                jsOnly: a.filter((k) => !b.includes(k)),
                cellsOnly: b.filter((k) => !a.includes(k)),
            });
        } else if (
            JSON.stringify(js.diagnostics) !== JSON.stringify(cells.diagnostics)
        ) {
            add("diagnostics only (set aside)", doc, {
                js: js.diagnostics,
                cells: cells.diagnostics,
            });
        } else {
            add("same", doc);
        }
    }
    fs.writeFileSync(
        path.join(outDir, "differences.jsonl"),
        differences.map((d) => JSON.stringify(d)).join("\n") + "\n",
    );
    const order = Object.keys(groups).sort(
        (a, b) => groups[b].length - groups[a].length,
    );
    let md = `# What the two cores show: results\n\n`;
    md += `Written by \`run.mjs\` (see \`README.md\`). ${docs.length} documents: `;
    md += `${docs.filter((d) => d.key.startsWith("case ")).length} spec cases, `;
    md += `${docs.filter((d) => d.key.startsWith("example ")).length} docs examples.\n\n`;
    md += `| group | documents |\n| --- | ---: |\n`;
    for (const g of order) md += `| ${g} | ${groups[g].length} |\n`;
    for (const g of order) {
        if (g === "same" || g.includes("set aside")) continue;
        md += `\n## ${g} (${groups[g].length})\n\n`;
        for (const d of differences.filter((d) => d.group === g)) {
            md += `- ${d.key}`;
            if (d.at) md += ` (${d.at})`;
            md += "\n";
        }
    }
    const byKind = {};
    for (const d of differences.filter((d) =>
        d.group.startsWith("kinds differ"),
    )) {
        for (const k of d.jsOnly)
            byKind[`drawn by the JavaScript core alone: ${k}`] =
                (byKind[`drawn by the JavaScript core alone: ${k}`] ?? 0) + 1;
        for (const k of d.cellsOnly)
            byKind[`drawn by the cells core alone: ${k}`] =
                (byKind[`drawn by the cells core alone: ${k}`] ?? 0) + 1;
    }
    md += `\n## Kinds drawn by one core alone, in documents that show the same\n\n| kind | documents |\n| --- | ---: |\n`;
    for (const [k, n] of Object.entries(byKind)
        .sort((a, b) => b[1] - a[1])
        .slice(0, 40))
        md += `| ${k} | ${n} |\n`;
    fs.writeFileSync(path.join(here, "results.md"), md);
    for (const g of order) console.log(`${groups[g].length}\t${g}`);
}

/** Runs again, in one process, the documents whose key matches `regex`,
 * into `out/raw-only.jsonl`, whose lines replace the last run's. */
async function runOnly(regex) {
    const out = path.join(outDir, "raw-only.jsonl");
    fs.rmSync(out, { force: true });
    await new Promise((resolve) =>
        spawn(
            "npx",
            [
                "vitest",
                "run",
                "--config",
                path.join(here, "vitest.config.ts"),
                "--reporter=dot",
                "load.run",
            ],
            {
                cwd: path.join(repo, "packages/doenetml-worker-javascript"),
                env: {
                    ...process.env,
                    CORE_COMPARE_OUT: out,
                    CORE_COMPARE_ONLY: regex,
                },
                stdio: ["ignore", "ignore", "inherit"],
            },
        ).on("exit", resolve),
    );
}

const only = process.argv.indexOf("--only");
if (only >= 0) await runOnly(process.argv[only + 1]);
else if (!process.argv.includes("--classify")) await run();
await annotate();
classify();
