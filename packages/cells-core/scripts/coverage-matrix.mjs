#!/usr/bin/env node
// Which tests reach which lines of the core.
//
// Builds the workspace's tests with coverage instrumentation, runs every
// test in a process of its own, and records the lines of
// crates/cells-core/src each one executed. The result is one table, test by
// line, in results/coverage/matrix.json.gz; scripts/coverage-report.mjs
// reads it and writes docs/rare-code.md.
//
// Usage: node scripts/coverage-matrix.mjs [--jobs N] [--filter substring]
//
// Needs the llvm-tools rustup component (`rustup component add
// llvm-tools-preview`) and the parser built, as `npm test` does.

import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const src = path.join(repo, "crates/cells-core/src") + path.sep;
const target = path.join(repo, "target/cov");
const out = path.join(repo, "results/coverage");

const args = process.argv.slice(2);
const arg = (name, fallback) => {
    const i = args.indexOf(name);
    return i < 0 ? fallback : args[i + 1];
};
const jobs = Number(arg("--jobs", os.cpus().length));
const filter = arg("--filter", "");

const sysroot = execFileSync("rustc", ["--print", "sysroot"]).toString().trim();
const host = execFileSync("rustc", ["-vV"])
    .toString()
    .match(/^host: (.*)$/m)[1];
const tools = path.join(sysroot, "lib/rustlib", host, "bin");
for (const tool of ["llvm-profdata", "llvm-cov"]) {
    if (!fs.existsSync(path.join(tools, tool))) {
        console.error(
            `${tool} not found: run \`rustup component add llvm-tools-preview\``,
        );
        process.exit(1);
    }
}

// The instrumented build has a target directory of its own, so it neither
// invalidates nor is invalidated by an ordinary build.
const buildEnv = {
    ...process.env,
    RUSTFLAGS: "-C instrument-coverage",
    CARGO_TARGET_DIR: target,
    LLVM_PROFILE_FILE: os.devNull,
};
console.error("building the instrumented tests");
const build = execFileSync(
    "cargo",
    [
        "test",
        "--workspace",
        "--no-run",
        "--features",
        "cells-core/testing",
        "--message-format=json",
    ],
    {
        cwd: repo,
        env: buildEnv,
        maxBuffer: 1 << 30,
        stdio: ["ignore", "pipe", "inherit"],
    },
);

/** Every test executable: where it is, and the directory cargo runs it in. */
const bins = [];
for (const line of build.toString().split("\n")) {
    if (!line.startsWith("{")) continue;
    const m = JSON.parse(line);
    if (!m.executable || !m.profile?.test) continue;
    const pkg = path.basename(path.dirname(m.manifest_path));
    const kind = m.target.kind[0];
    bins.push({
        exe: m.executable,
        cwd: path.dirname(m.manifest_path),
        // `tests/repeat` for an integration test; `cells-core` for a
        // crate's unit tests.
        label: kind === "test" ? `tests/${m.target.name}` : pkg,
        unit: kind !== "test",
        pkg,
    });
}

/**
 * The group a test belongs to: what it is a test of. A component's spec is
 * a group, a file of integration tests is a group, and a module's unit
 * tests are a group.
 */
function groupOf(bin, name) {
    if (!bin.unit) return { group: bin.label, kind: "integration" };
    const parts = name.split("::");
    const spec = parts.findIndex((p) => p === "spec" || p.endsWith("_spec"));
    if (spec >= 0) {
        const component =
            parts[spec] === "spec"
                ? parts[spec - 1]
                : parts[spec].slice(0, -"_spec".length);
        return { group: `spec/${component}`, kind: "spec" };
    }
    const module = parts
        .slice(0, -1)
        .filter((p) => p !== "tests" && p !== "test")
        .join("::");
    return { group: `unit/${bin.pkg}::${module}`, kind: "unit" };
}

const tests = [];
for (const bin of bins) {
    const listed = execFileSync(bin.exe, ["--list", "--format", "terse"], {
        cwd: bin.cwd,
        env: { ...process.env, LLVM_PROFILE_FILE: os.devNull },
        maxBuffer: 1 << 26,
    }).toString();
    for (const line of listed.split("\n")) {
        const m = line.match(/^(.*): test$/);
        if (!m) continue;
        const id = `${bin.label}::${m[1]}`;
        if (filter && !id.includes(filter)) continue;
        tests.push({ id, name: m[1], bin, ...groupOf(bin, m[1]) });
    }
}
console.error(`${tests.length} tests in ${bins.length} executables`);

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "cells-cov-"));

function run(cmd, argv, options) {
    return new Promise((resolve) => {
        const child = spawn(cmd, argv, options);
        const chunks = [];
        child.stdout?.on("data", (c) => chunks.push(c));
        child.on("close", (code) =>
            resolve({ code, stdout: Buffer.concat(chunks) }),
        );
        child.on("error", () => resolve({ code: -1, stdout: Buffer.alloc(0) }));
    });
}

/** file -> every line the compiler instrumented, over all executables. */
const instrumented = new Map();
/** file -> source line of each function's first line. */
const functions = new Map();

/** Parse one test's lcov export into file -> sorted lines it executed. */
function readLcov(text) {
    const hits = {};
    let file = null;
    let lines, all, fns;
    for (const line of text.split("\n")) {
        if (line.startsWith("SF:")) {
            const p = line.slice(3);
            if (p.startsWith(src)) {
                file = p.slice(src.length);
                lines = [];
                all = instrumented.get(file);
                if (!all) instrumented.set(file, (all = new Set()));
                fns = functions.get(file);
                if (!fns) functions.set(file, (fns = new Set()));
            } else file = null;
        } else if (file === null) continue;
        else if (line.startsWith("DA:")) {
            const comma = line.indexOf(",");
            const n = Number(line.slice(3, comma));
            all.add(n);
            if (line.slice(comma + 1) !== "0") lines.push(n);
        } else if (line.startsWith("FN:")) {
            fns.add(Number(line.slice(3, line.indexOf(","))));
        } else if (line === "end_of_record") {
            if (lines.length) hits[file] = lines.sort((a, b) => a - b);
            file = null;
        }
    }
    return hits;
}

/** Sorted lines as flat [start, length, start, length, ...] runs. */
function runs(lines) {
    const r = [];
    for (const n of lines) {
        if (r.length && r[r.length - 2] + r[r.length - 1] === n)
            r[r.length - 1]++;
        else r.push(n, 1);
    }
    return r;
}

async function measure(test, index) {
    const raw = path.join(tmp, `${index}.profraw`);
    const data = path.join(tmp, `${index}.profdata`);
    const started = Date.now();
    const ran = await run(test.bin.exe, ["--exact", test.name], {
        cwd: test.bin.cwd,
        env: { ...process.env, LLVM_PROFILE_FILE: raw },
        stdio: ["ignore", "ignore", "ignore"],
    });
    test.ms = Date.now() - started;
    test.ok = ran.code === 0;
    test.hits = {};
    if (!fs.existsSync(raw)) return;
    await run(
        path.join(tools, "llvm-profdata"),
        ["merge", "-sparse", raw, "-o", data],
        { stdio: "ignore" },
    );
    const exported = await run(
        path.join(tools, "llvm-cov"),
        [
            "export",
            "-format=lcov",
            `-instr-profile=${data}`,
            test.bin.exe,
            "--ignore-filename-regex=(/\\.cargo/|/rustc/)",
        ],
        { stdio: ["ignore", "pipe", "ignore"] },
    );
    const hits = readLcov(exported.stdout.toString());
    for (const file in hits) test.hits[file] = runs(hits[file]);
    fs.rmSync(raw, { force: true });
    fs.rmSync(data, { force: true });
}

let next = 0;
let done = 0;
await Promise.all(
    Array.from({ length: jobs }, async () => {
        while (next < tests.length) {
            const index = next++;
            await measure(tests[index], index);
            if (++done % 50 === 0 || done === tests.length)
                console.error(`${done}/${tests.length}`);
        }
    }),
);
fs.rmSync(tmp, { recursive: true, force: true });

const failed = tests.filter((t) => !t.ok);
for (const t of failed) console.error(`failed: ${t.id}`);

const git = (...a) => execFileSync("git", a, { cwd: repo }).toString().trim();
const matrix = {
    commit: git("rev-parse", "--short", "HEAD"),
    dirty: git("status", "--porcelain", "--", "crates").length > 0,
    files: Object.fromEntries(
        [...instrumented.keys()].sort().map((file) => [
            file,
            {
                lines: runs([...instrumented.get(file)].sort((a, b) => a - b)),
                functions: [...functions.get(file)].sort((a, b) => a - b),
            },
        ]),
    ),
    tests: tests.map((t) => ({
        id: t.id,
        group: t.group,
        kind: t.kind,
        ok: t.ok,
        ms: t.ms,
        hits: t.hits,
    })),
};
fs.mkdirSync(out, { recursive: true });
const file = path.join(out, "matrix.json.gz");
fs.writeFileSync(file, zlib.gzipSync(JSON.stringify(matrix)));
console.error(
    `${path.relative(repo, file)}: ${tests.length} tests, ${failed.length} failed, ` +
        `${Object.keys(matrix.files).length} files`,
);
