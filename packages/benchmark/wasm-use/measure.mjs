#!/usr/bin/env node
/**
 * Runs documents in the instrumented cells wasm (`./instrument.mjs`) and
 * writes, for each, which functions ran and when, to
 * `.bench/wasm-use/run-<time>/<group>.jsonl`; `./report.mjs` reads the last.
 *
 *     node wasm-use/measure.mjs [group...] [--sample=N]
 *
 * The groups, all of this repository:
 *
 * - `docs`: each example of docs-nextra;
 * - `fixtures`: this suite's real and sample documents;
 * - `cypress`: the documents of the end-to-end tests;
 * - `spec`: the cases of `docs/principles` and `docs/tags`, with their steps.
 *
 * `--sample=N` takes N documents of each group, the same ones each time.
 * `SHARDS` processes (3) run side by side, each of about 4 GB; a document that holds one for
 * `HANG_MS` is noted and skipped.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { parse as parseYaml } from "yaml";
import { collectCorpus } from "../../test-cypress/parity/corpus.mjs";
import { fixtureText, listFixtures } from "../src/fixtures.mjs";

const here = import.meta.dirname;
const base = path.resolve(here, "../.bench/wasm-use");
/** This run's own folder, so that no run touches another's files. */
const out = path.join(
    base,
    `run-${new Date().toISOString().replace(/[:.]/g, "-")}`,
);
const repo = path.resolve(here, "../../..");
const shards = Number(process.env.SHARDS ?? 3);
const HANG_MS = Number(process.env.HANG_MS ?? 60_000);

const args = process.argv.slice(2);
const sample = Number(
    args.find((a) => a.startsWith("--sample="))?.split("=")[1] ?? 0,
);
const named = args.filter((a) => !a.startsWith("--"));

function specCases() {
    const cases = [];
    for (const dir of ["docs/principles", "docs/tags"]) {
        for (const file of fs.readdirSync(path.join(repo, dir)).sort()) {
            if (!file.endsWith(".md")) continue;
            const text = fs.readFileSync(path.join(repo, dir, file), "utf8");
            for (const m of text.matchAll(
                /^( *)```yaml case\s*\n([\s\S]*?)^\1```\s*$/gm,
            )) {
                let c;
                try {
                    c = parseYaml(m[2].replaceAll(`\n${m[1]}`, "\n"));
                } catch {
                    continue;
                }
                if (typeof c?.doenetML !== "string") continue;
                cases.push({
                    key: `${dir.slice(5)}/${file}: ${c.name}`,
                    doenetML: c.doenetML,
                    steps: c.steps ?? [],
                    variants: c.variants,
                    flags: c.flags,
                    styleOverrides: c.styleOverrides,
                });
            }
        }
    }
    return cases;
}

const GROUPS = {
    docs: () =>
        collectCorpus({ sources: ["docs"] }).map((d) => ({
            key: d.origin,
            doenetML: d.doenetML,
        })),
    fixtures: () =>
        listFixtures()
            .filter((f) => f.tier !== "synthetic")
            .map((f) => ({ key: f.name, doenetML: fixtureText(f) })),
    cypress: () =>
        collectCorpus({ sources: ["cypress"] }).map((d) => ({
            key: d.origin,
            doenetML: d.doenetML,
        })),
    spec: specCases,
};

/** The vitest processes running, stopped with this one. */
const running = new Set();
function stop(child) {
    try {
        process.kill(-child.pid, "SIGKILL");
    } catch {
        // It has ended.
    }
}
process.on("exit", () => running.forEach(stop));
for (const signal of ["SIGINT", "SIGTERM"])
    process.on(signal, () => process.exit(1));

/** Runs shard `i` of `docs`, past any document that ends or holds it. */
async function runShard(group, i, count, docsFile, from = i) {
    const file = path.join(out, `${group}-${i}.jsonl`);
    const at = `${file}.${from}.at`;
    const child = spawn(
        "npx",
        ["vitest", "run", "--config", path.join(here, "vitest.config.ts")],
        {
            env: {
                ...process.env,
                USE_OUT: file,
                USE_AT: at,
                USE_WASM: path.join(base, "build/instrumented.wasm"),
                USE_DOCS: docsFile,
                USE_FROM: String(from),
                USE_SHARDS: String(shards),
                USE_BATCH: process.env.BATCH ?? "1000",
            },
            stdio: ["ignore", "ignore", "pipe"],
            // Its own group, so that stopping it stops vitest's processes.
            detached: true,
        },
    );
    let errors = "";
    child.stderr.on("data", (d) => (errors = (errors + d).slice(-4000)));
    running.add(child);
    const exited = new Promise((ok) =>
        child.on("exit", () => {
            running.delete(child);
            ok(true);
        }),
    );
    let last;
    let since = Date.now();
    for (;;) {
        const done = await Promise.race([
            exited,
            new Promise((ok) => setTimeout(() => ok(false), 1000)),
        ]);
        const state = fs.existsSync(at) ? fs.readFileSync(at, "utf8") : "";
        if (!done && state !== last) {
            last = state;
            since = Date.now();
        }
        if (!done && Date.now() - since < HANG_MS) continue;
        if (!done) {
            stop(child);
            await exited;
        }
        if (!state) throw Error(`shard ${i} didn't start:\n${errors}`);
        const now = JSON.parse(state);
        if (now.done) return;
        if (now.next !== undefined)
            return runShard(group, i, count, docsFile, now.next);
        const skipped = { key: now.k, skipped: done ? "crash" : "hang" };
        fs.appendFileSync(file, JSON.stringify(skipped) + "\n");
        console.error(`${group} ${now.k}: ${skipped.skipped}, skipped`);
        if (now.k + shards >= count) return;
        return runShard(group, i, count, docsFile, now.k + shards);
    }
}

fs.mkdirSync(out, { recursive: true });
for (const group of named.length ? named : Object.keys(GROUPS)) {
    let docs = GROUPS[group]();
    if (sample) {
        const rank = (d) => createHash("sha256").update(d.key).digest("hex");
        docs = docs
            .map((d) => [rank(d), d])
            .sort(([a], [b]) => (a < b ? -1 : 1))
            .slice(0, sample)
            .map(([, d]) => d);
    }
    const docsFile = path.join(out, `${group}-docs.json`);
    fs.writeFileSync(docsFile, JSON.stringify(docs));
    const started = Date.now();
    const parts = [...Array(Math.min(shards, docs.length)).keys()];
    await Promise.all(
        parts.map((i) => runShard(group, i, docs.length, docsFile)),
    );
    const lines = parts.map((i) =>
        fs.readFileSync(path.join(out, `${group}-${i}.jsonl`), "utf8"),
    );
    fs.writeFileSync(path.join(out, `${group}.jsonl`), lines.join(""));
    console.log(
        `${group}: ${docs.length} documents in ${Math.round((Date.now() - started) / 1000)} s`,
    );
}
