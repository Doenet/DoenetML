// The prototype viewer (cells core) against the JS viewer, each from its own
// standalone build on the same host page (embed.html, as PreTeXt loads it):
// the evidence for "not slower than the JS viewer". One server per build
// (serve.mjs, STANDALONE_DIR), and tti.mjs's visits interleaved round by
// round, cells then JS, so that drift lands on both alike. Writes each
// visit to .bench/tti/versus-<build>.jsonl and the table, medians with
// their range, to .bench/tti/versus.md. See METHOD.md, "Against the JS
// viewer".
//
//   node browser/tti/versus.mjs
//
// env: DOCS=a,b  ROUNDS=5  SLOW_ROUNDS=3  SLOW_DOCS=a,b
//      CELLS_DIR (default packages/doenetml-prototype/dist-standalone)
//      JS_DIR    (default packages/standalone/dist)
// Fast 4G is visited cold then warm each round, Slow 4G cold only.
import { spawn, spawnSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { resolve } from "node:path";
import { DOCS as DOCMETA, outDir, packageRoot, repoRoot } from "./common.mjs";

const DOCS = (
    process.env.DOCS ??
    "sample-headed-text,sample-triangle-medians,sample-quadratic-inputs,homework,lesson"
).split(",");
const SLOW_DOCS = (
    process.env.SLOW_DOCS ?? "sample-headed-text,homework"
).split(",");
const ROUNDS = Number(process.env.ROUNDS ?? 5);
const SLOW_ROUNDS = Number(process.env.SLOW_ROUNDS ?? 3);
const BUILDS = [
    {
        name: "cells",
        dir:
            process.env.CELLS_DIR ??
            resolve(repoRoot, "packages/doenetml-prototype/dist-standalone"),
        port: 4180,
    },
    {
        name: "js",
        dir:
            process.env.JS_DIR ?? resolve(repoRoot, "packages/standalone/dist"),
        port: 4181,
    },
];
for (const d of [...DOCS, ...SLOW_DOCS])
    if (!DOCMETA[d]) throw new Error(`unknown document ${d}`);
for (const { name, dir } of BUILDS)
    if (!existsSync(resolve(dir, "doenet-standalone.js")))
        throw new Error(
            `${name}: no doenet-standalone.js in ${dir}: build it first`,
        );

mkdirSync(outDir, { recursive: true });
const out = (name) => resolve(outDir, `versus-${name}.jsonl`);
for (const { name } of BUILDS) rmSync(out(name), { force: true });

async function serve({ dir, port }) {
    const server = spawn(process.execPath, ["browser/tti/serve.mjs"], {
        cwd: packageRoot,
        env: { ...process.env, STANDALONE_DIR: dir, TTI_PORT: String(port) },
        stdio: ["ignore", "pipe", "inherit"],
    });
    // It precompresses every file before it listens.
    await new Promise((ok, fail) => {
        server.stdout.on(
            "data",
            (d) => String(d).includes("server on") && ok(),
        );
        server.on("exit", (code) =>
            fail(new Error(`serve.mjs exited ${code}`)),
        );
    });
    return server;
}

function visit({ name, port }, docs, nets, visits) {
    const result = spawnSync(process.execPath, ["browser/tti/tti.mjs"], {
        cwd: packageRoot,
        env: {
            ...process.env,
            PAGE: "embed",
            TTI_PORT: String(port),
            OUT: out(name),
            DOCS: docs.join(","),
            NETS: nets,
            RUNS: "1",
            VISITS: String(visits),
        },
        stdio: "inherit",
    });
    if (result.status !== 0) throw new Error(`tti.mjs failed for ${name}`);
}

const servers = [];
try {
    for (const build of BUILDS) servers.push(await serve(build));
    for (let r = 0; r < ROUNDS; r++)
        for (const build of BUILDS) visit(build, DOCS, "fast4g", 2);
    for (let r = 0; r < SLOW_ROUNDS; r++)
        for (const build of BUILDS) visit(build, SLOW_DOCS, "slow4g", 1);
} finally {
    for (const s of servers) s.kill();
}

// The table. TTI as METHOD.md defines it: the frame after the armed one,
// plus, for a document that is typed into, the keystroke's frame.
const tti = (r) => {
    const armed = r.marks?.armedFrame;
    if (!armed) return null;
    if (!r.tti || r.tti.timeout) return armed;
    return armed + (r.tti.frame - r.tti.key);
};
const metrics = {
    FCP: (r) => r.marks?.fcp ?? null,
    math1: (r) => r.mjxFirst,
    TTI: tti,
};
const median = (xs) => {
    const s = [...xs].sort((a, b) => a - b);
    const m = s.length >> 1;
    return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};
const sec = (ms) => (ms / 1000).toFixed(2);
const runs = Object.fromEntries(
    BUILDS.map(({ name }) => [
        name,
        readFileSync(out(name), "utf8")
            .trim()
            .split("\n")
            .map((l) => JSON.parse(l)),
    ]),
);
const rows = [];
const slower = [];
const groups = [
    ...DOCS.flatMap((doc) => [
        [doc, "fast4g", "cold"],
        [doc, "fast4g", "warm"],
    ]),
    ...SLOW_DOCS.map((doc) => [doc, "slow4g", "cold"]),
];
for (const [doc, net, kind] of groups) {
    const cells = [];
    const deltas = {};
    for (const [metric, of] of Object.entries(metrics)) {
        const per = BUILDS.map(({ name }) =>
            runs[name]
                .filter(
                    (r) => r.doc === doc && r.net === net && r.kind === kind,
                )
                .map(of)
                .filter((v) => v != null),
        );
        if (per.some((xs) => xs.length === 0)) {
            cells.push("–", "–");
            continue;
        }
        const [c, j] = per.map(median);
        cells.push(
            ...per.map(
                (xs) =>
                    `${sec(median(xs))} (${sec(Math.min(...xs))}–${sec(Math.max(...xs))})`,
            ),
        );
        deltas[metric] = c - j;
    }
    const flag =
        deltas.TTI > 0 || deltas.FCP > 0
            ? `cells slower: ${["TTI", "FCP"]
                  .filter((m) => deltas[m] > 0)
                  .map((m) => `${m} +${sec(deltas[m])} s`)
                  .join(", ")}`
            : "";
    if (flag) slower.push(`${doc} ${net} ${kind}: ${flag}`);
    rows.push(
        `| ${doc} | ${net} ${kind} | ${cells.join(" | ")} | ${deltas.TTI != null ? (deltas.TTI > 0 ? "+" : "") + sec(deltas.TTI) : "–"} | ${flag} |`,
    );
}
const n = (name) => runs[name].filter((r) => r.error).length;
const table = [
    `Cells (prototype standalone) against JS (\`@doenet/standalone\`), embed page, seconds: median (min–max) of ${ROUNDS} interleaved rounds on Fast 4G, ${SLOW_ROUNDS} on Slow 4G. ΔTTI is cells − JS.`,
    "",
    "| document | network | FCP cells | FCP JS | math1 cells | math1 JS | TTI cells | TTI JS | ΔTTI | |",
    "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ...rows,
    "",
    `Visits with an error: cells ${n("cells")}, JS ${n("js")}.`,
    slower.length
        ? `\nCells slower:\n${slower.map((s) => `- ${s}`).join("\n")}`
        : "\nCells is nowhere slower.",
];
writeFileSync(resolve(outDir, "versus.md"), table.join("\n") + "\n");
console.log(table.join("\n"));
