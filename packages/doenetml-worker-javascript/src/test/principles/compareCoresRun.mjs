#!/usr/bin/env node
/**
 * Runs documents on both cores and prints what differs, in groups, the most
 * frequent first. `docs/principles/README.md`, "Comparing the cores on many
 * documents", says how to use it.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";

const { values: v, positionals } = parseArgs({
    allowPositionals: true,
    options: {
        act: { type: "string", default: "2" },
        reload: { type: "boolean", default: false },
        seed: { type: "string", default: "1" },
        steps: { type: "string", default: "40" },
        variants: { type: "string" },
        part: { type: "string", default: "1/1" },
        timeout: { type: "string", default: "60" },
        out: { type: "string" },
        groups: { type: "string", default: "60" },
    },
});
const packageDir = path.resolve(import.meta.dirname, "../../..");
const KINDS = /\.(json|md|doenet|doenetml|xml|txt)$/i;
const filesIn = (p) =>
    fs.statSync(p).isDirectory()
        ? fs
              .readdirSync(p)
              .sort()
              .flatMap((f) => filesIn(path.join(p, f)))
        : KINDS.test(p)
          ? [path.resolve(p)]
          : [];
const files = positionals.flatMap((p) => {
    if (!fs.existsSync(p)) throw Error(`no file or folder ${p}`);
    return filesIn(p);
});
const part = v.part.split("/").map(Number);
if (files.length === 0 || !(part[0] >= 1 && part[0] <= part[1])) {
    console.error(
        "usage: node compareCoresRun.mjs [--act N] [--steps N] [--reload] [--seed N] [--variants N] [--part i/n] [--timeout seconds] [--out file] [--groups N] <file or folder>...",
    );
    process.exit(2);
}
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "compare-cores-"));
const output = path.join(dir, "run.jsonl");
const docs = [];
let total = Infinity;
let ended = false;
let read = 0;
let last;
function readOutput() {
    if (!fs.existsSync(output)) return false;
    const text = fs.readFileSync(output, "utf8");
    const whole = text.lastIndexOf("\n") + 1;
    const lines = text.slice(read, whole).split("\n").filter(Boolean);
    read = whole;
    for (const line of lines.map((l) => JSON.parse(l))) {
        if (line.total !== undefined) total = line.total;
        else if (line.end) ended = true;
        else {
            docs[line.i] = { ...docs[line.i], ...line };
            last = line.i;
        }
    }
    return lines.length > 0;
}

/** One process, from document `from`: until it ends, or nothing has
 * happened for the time allowed. */
function run(from) {
    return new Promise((resolve) => {
        const child = spawn(
            "npx",
            ["vitest", "run", "src/test/principles/compareCores.test.ts"],
            {
                cwd: packageDir,
                detached: true,
                env: {
                    ...process.env,
                    COMPARE_CORES: JSON.stringify({
                        files,
                        output,
                        from,
                        part,
                        variants: v.variants ? Number(v.variants) : undefined,
                        options: {
                            rounds: Number(v.act),
                            maxSteps: Number(v.steps),
                            seed: Number(v.seed),
                            reload: v.reload,
                        },
                    }),
                },
            },
        );
        let log = "";
        for (const s of [child.stdout, child.stderr]) {
            s.on("data", (d) => (log = (log + d).slice(-4000)));
        }
        let quiet = Date.now();
        let started = false;
        let stopped = false;
        const watch = setInterval(() => {
            if (readOutput()) [quiet, started] = [Date.now(), true];
            // The first word takes longer: the test runner starts.
            const allowed = started ? Number(v.timeout) : 180;
            if (Date.now() - quiet > allowed * 1000) {
                stopped = true;
                process.kill(-child.pid, "SIGKILL");
            }
        }, 500);
        child.on("close", () => {
            clearInterval(watch);
            readOutput();
            resolve({ stopped, log });
        });
    });
}

let from = 0;
while (!ended && from < total) {
    last = undefined;
    const { stopped, log } = await run(from);
    if (last === undefined) {
        console.error(`the run did not start:\n${log}`);
        process.exit(1);
    }
    const doc = docs[last];
    if (!doc.differences) {
        const core = doc.doing.split(":")[0];
        const what = stopped
            ? `no answer in ${v.timeout} s`
            : "the process ended";
        doc.steps = 0;
        doc.differences = [
            {
                kind: `${core} stops`,
                group: what,
                line: `${what}: ${doc.doing}`,
            },
        ];
    }
    from = last + 1;
}
fs.rmSync(dir, { recursive: true });

const groups = new Map();
for (const doc of docs) {
    for (const d of doc.differences) {
        const key = `${d.kind}: ${d.group}`;
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push({ doc, line: d.line });
    }
}
// A throw or a stop first, then by how many documents; what the JavaScript
// core does to itself at a reload, and chance, last.
const rank = (key) =>
    /^(js |cells |both |the tool )?.*(throws?|stops):/.test(key)
        ? 0
        : /^js reload|\(random document\)/.test(key)
          ? 2
          : 1;
const sorted = [...groups].sort(
    ([a, x], [b, y]) => rank(a) - rank(b) || y.length - x.length,
);
for (const [key, all] of sorted.slice(0, Number(v.groups))) {
    const { doc, line } = all.reduce((a, b) =>
        b.doc.doenetML.length < a.doc.doenetML.length ? b : a,
    );
    console.log(`${all.length}× ${key}\n    ${doc.name}: ${line}`);
}
if (sorted.length > Number(v.groups)) {
    console.log(`… ${sorted.length - Number(v.groups)} more groups (--groups)`);
}
const differing = docs.filter((d) => d.differences.length > 0);
console.log(
    `${docs.length} documents, ${docs.reduce((n, d) => n + d.steps, 0)} steps: ${docs.length - differing.length} agree, ${differing.length} differ, in ${groups.size} groups`,
);
if (v.out) fs.writeFileSync(v.out, JSON.stringify(differing, null, 1));
