#!/usr/bin/env node
// Which code few tests reach: reads results/coverage/matrix.json.gz
// (scripts/coverage-matrix.mjs) and writes docs/rare-code.md.
//
// Usage: node scripts/coverage-report.mjs [--stdout]

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const srcDir = path.join(repo, "crates/cells-core/src");
const matrix = JSON.parse(
    zlib.gunzipSync(
        fs.readFileSync(path.join(repo, "results/coverage/matrix.json.gz")),
    ),
);

/** A line is rare when at most this many groups reach it. */
const RARE = 2;

/**
 * A test that reaches more than this many times the median test's lines is
 * a sweep: it runs every golden document, or generated ones, rather than
 * one feature. It reaches most of the core whatever it is for, so it says
 * nothing about what needs a line and is not counted as reaching it. The
 * report lists the tests this takes out.
 */
const SWEEP = 2;

const reached = (t) => {
    let n = 0;
    for (const r of Object.values(t.hits))
        for (let i = 1; i < r.length; i += 2) n += r[i];
    return n;
};
const sizes = matrix.tests.map(reached).sort((a, b) => a - b);
const median = sizes[sizes.length >> 1];
const sweeps = matrix.tests.filter(
    (t) => t.kind !== "unit" && reached(t) > SWEEP * median,
);
const isSweep = new Set(sweeps.map((t) => t.id));

/**
 * Source that is itself a test, not the core: specs, test files, and every
 * module whose `mod` line is under `#[cfg(test)]` or
 * `#[cfg(feature = "testing")]`.
 */
const testModules = [];
for (const file of fs.readdirSync(srcDir, { recursive: true })) {
    if (!file.endsWith(".rs")) continue;
    const text = fs.readFileSync(path.join(srcDir, file), "utf8");
    const dir = /(^|\/)(mod|lib)\.rs$/.test(file)
        ? path.dirname(file)
        : file.slice(0, -".rs".length);
    const gated =
        /#\[cfg\((?:test|feature = "testing")\)\]\n(?:#\[[^\n]*\]\n)*(?:pub(?:\([a-z]+\))? )?mod (\w+);/g;
    for (const m of text.matchAll(gated))
        testModules.push(path.join(dir, m[1]).replace(/^\.\//, ""));
}
const isTestFile = (file) =>
    /\.(spec|test)\.rs$/.test(file) ||
    testModules.some((m) => file === `${m}.rs` || file.startsWith(`${m}/`));

// ---- The groups ------------------------------------------------------

const groups = new Map();
for (const t of matrix.tests) {
    if (isSweep.has(t.id)) continue;
    let g = groups.get(t.group);
    if (!g) {
        g = {
            name: t.group,
            // A unit test of a module is that module testing itself: it
            // shows the code works, not that anything needs it.
            role: t.kind === "unit" ? "unit" : "goal",
            tests: 0,
            index: groups.size,
        };
        groups.set(t.group, g);
    }
    g.tests++;
}
const groupList = [...groups.values()];
const goals = groupList.filter((g) => g.role === "goal");

// ---- The lines -------------------------------------------------------

const expand = (runs) => {
    const lines = [];
    for (let i = 0; i < runs.length; i += 2)
        for (let k = 0; k < runs[i + 1]; k++) lines.push(runs[i] + k);
    return lines;
};

/** file -> { text, lines: Map(line -> {goals:Set, unit, sweep}), fnAt } */
const files = new Map();
for (const [file, info] of Object.entries(matrix.files)) {
    if (isTestFile(file)) continue;
    const text = fs.readFileSync(path.join(srcDir, file), "utf8").split("\n");
    // `#[cfg(test)] mod x { ... }` at the top level, to its closing brace.
    const inTest = new Set();
    for (let i = 0; i < text.length; i++) {
        if (text[i] !== "#[cfg(test)]") continue;
        let j = i + 1;
        while (j < text.length && text[j].startsWith("#[")) j++;
        if (!/^(pub(\(crate\))? )?mod \w+ \{/.test(text[j] ?? "")) continue;
        for (; j < text.length && text[j] !== "}"; j++) inTest.add(j + 1);
    }
    const lines = new Map();
    for (const n of expand(info.lines))
        if (!inTest.has(n))
            lines.set(n, { goals: new Set(), unit: false, sweep: false });
    // Function starts whose source line names a function; a closure's
    // lines count with the function around it.
    const fns = [];
    for (const n of info.functions) {
        if (inTest.has(n)) continue;
        const m = (text[n - 1] ?? "").match(/\bfn (\w+)/);
        if (m)
            fns.push({
                line: n,
                name: m[1],
                constant: /\bconst fn\b/.test(text[n - 1]),
            });
    }
    files.set(file, { lines, fns });
}

for (const t of matrix.tests) {
    const g = isSweep.has(t.id) ? null : groups.get(t.group);
    for (const [file, hit] of Object.entries(t.hits)) {
        const f = files.get(file);
        if (!f) continue;
        for (const n of expand(hit)) {
            const line = f.lines.get(n);
            if (!line) continue;
            if (!g) line.sweep = true;
            else if (g.role === "goal") line.goals.add(g.index);
            else line.unit = true;
        }
    }
}

/** The enclosing function of a line: the last one starting at or before it. */
function fnOf(f, n) {
    let lo = 0;
    let hi = f.fns.length - 1;
    let found = null;
    while (lo <= hi) {
        const mid = (lo + hi) >> 1;
        if (f.fns[mid].line <= n) {
            found = f.fns[mid];
            lo = mid + 1;
        } else hi = mid - 1;
    }
    return found;
}

// ---- The tallies -----------------------------------------------------

const classes = ["none", "unit", "sweep", "rare", "some", "many"];
const classOf = (line) => {
    const n = line.goals.size;
    if (n === 0) return line.unit ? "unit" : line.sweep ? "sweep" : "none";
    if (n <= RARE) return "rare";
    return n <= 10 ? "some" : "many";
};
const zero = () => Object.fromEntries(classes.map((c) => [c, 0]));

const total = zero();
const byModule = new Map();
const byFile = new Map();
const byFn = new Map();
const exclusive = new Map(goals.map((g) => [g.index, new Map()]));
const reach = new Map(groupList.map((g) => [g.index, 0]));
let all = 0;

const moduleOf = (file) => {
    const parts = file.split("/");
    parts.pop();
    return parts.slice(0, 3).join("/") || "(root)";
};
const bump = (map, key, cls) => {
    let t = map.get(key);
    if (!t) map.set(key, (t = { ...zero(), total: 0 }));
    t[cls]++;
    t.total++;
    return t;
};

for (const [file, f] of files) {
    for (const [n, line] of f.lines) {
        const cls = classOf(line);
        // A `const fn` no test reaches ran when the crate was compiled,
        // where coverage does not see it.
        if (cls === "none" && fnOf(f, n)?.constant) continue;
        all++;
        total[cls]++;
        bump(byModule, moduleOf(file), cls);
        bump(byFile, file, cls);
        for (const g of line.goals) reach.set(g, reach.get(g) + 1);
        if (cls === "rare" || cls === "none" || cls === "unit") {
            const fn = fnOf(f, n);
            const key = fn ? `${file}:${fn.line}` : `${file}:0`;
            let t = byFn.get(key);
            if (!t)
                byFn.set(
                    key,
                    (t = {
                        file,
                        line: fn?.line ?? 0,
                        name: fn?.name ?? "(top level)",
                        rare: 0,
                        none: 0,
                        unit: 0,
                        goals: new Map(),
                    }),
                );
            t[cls]++;
            if (cls === "rare")
                for (const g of line.goals)
                    t.goals.set(g, (t.goals.get(g) ?? 0) + 1);
        }
        if (line.goals.size === 1) {
            const [g] = line.goals;
            const where = exclusive.get(g);
            where.set(file, (where.get(file) ?? 0) + 1);
        }
    }
}

// ---- The report ------------------------------------------------------

const pct = (n, of) => (of ? `${((100 * n) / of).toFixed(1)}%` : "");
const table = (head, rows) =>
    [
        `| ${head.join(" | ")} |`,
        `|${head.map(() => "---").join("|")}|`,
        ...rows.map((r) => `| ${r.join(" | ")} |`),
    ].join("\n");
const sum = (map) => [...map.values()].reduce((a, b) => a + b, 0);
const top = (map, n) =>
    [...map.entries()]
        .sort((a, b) => b[1] - a[1])
        .slice(0, n)
        .map(([k, v]) => `\`${k}\` ${v}`)
        .join(", ");
const groupName = (i) => groupList[i].name;

const failed = matrix.tests.filter((t) => !t.ok);
const out = [];
out.push(`# Rare code

Which lines of the core few tests reach, generated by
\`scripts/coverage-report.mjs\` from a coverage run of every test
(\`scripts/coverage-matrix.mjs\`) at \`${matrix.commit}\`${matrix.dirty ? " with uncommitted changes" : ""}. Regenerate
it with \`npm run coverage\`; do not edit it.

## How to read it

Every test ran in a process of its own, and the lines of
\`crates/cells-core/src\` it executed were recorded. Tests are put in
groups by what they test:

- a **goal** is a component's spec (\`spec/circle\`) or a file of
  integration tests (\`tests/repeat\`): ${goals.length} groups;
- a **unit** group is a module's own unit tests. It shows the code works,
  not that anything needs it, so it is not counted as reaching a line;
- a **sweep** is a test that reaches more than ${SWEEP} times the median
  test's ${median} lines: it runs every golden document, or generated
  ones, rather than one feature. It reaches most of the core whatever it
  is for, and is not counted either. The ${sweeps.length} sweeps are listed at the end.

A line is **rare** when at most ${RARE} goals reach it. Test code
(\`*.spec.rs\`, \`*.test.rs\`, and modules under \`#[cfg(test)]\` or the
\`testing\` feature) is left
out. ${matrix.tests.length} tests in ${groupList.length} groups${failed.length ? `; ${failed.length} failed and may reach less than they should (${failed.map((t) => `\`${t.id}\``).join(", ")})` : ""}.

A \`const fn\` no test reaches is left out too: it ran when the crate was
compiled, where coverage does not see it.

Only this workspace's Rust tests are run. Code reached only through the
wasm bridge or the JavaScript worker's parity suite shows as reached by
no test.

What this shows is reach, not need. A line many goals reach may be needed
by one of them; a line no goal reaches may be untested rather than
unneeded. Rare code is where to look, not what to delete.

## Lines by how many goals reach them

${table(
    ["reached by", "lines", "share"],
    [
        ["no test", total.none, pct(total.none, all)],
        ["unit tests only", total.unit, pct(total.unit, all)],
        ["sweeps only", total.sweep, pct(total.sweep, all)],
        [`1 to ${RARE} goals (rare)`, total.rare, pct(total.rare, all)],
        [`${RARE + 1} to 10 goals`, total.some, pct(total.some, all)],
        ["more than 10 goals", total.many, pct(total.many, all)],
        ["**all**", all, ""],
    ],
)}

## Modules by rare lines

${table(
    ["module", "lines", "rare", "share", "no goal", "share"],
    [...byModule.entries()]
        .sort((a, b) => b[1].rare - a[1].rare)
        .map(([m, t]) => {
            const none = t.none + t.unit + t.sweep;
            return [
                `\`${m}\``,
                t.total,
                t.rare,
                pct(t.rare, t.total),
                none,
                pct(none, t.total),
            ];
        }),
)}

"No goal" is lines reached by no test, by unit tests only or by sweeps
only.

## Files by rare lines

${table(
    ["file", "lines", "rare", "share", "no goal"],
    [...byFile.entries()]
        .sort((a, b) => b[1].rare - a[1].rare)
        .slice(0, 50)
        .map(([f, t]) => [
            `\`${f}\``,
            t.total,
            t.rare,
            pct(t.rare, t.total),
            t.none + t.unit + t.sweep,
        ]),
)}

## Functions by rare lines

The goals named are the ones that reach the function's rare lines, with
how many of them each reaches.

${table(
    ["function", "rare lines", "reached by"],
    [...byFn.values()]
        .filter((t) => t.rare > 0)
        .sort((a, b) => b.rare - a.rare)
        .slice(0, 80)
        .map((t) => [
            `\`${t.file}:${t.line}\` \`${t.name}\``,
            t.rare,
            [...t.goals.entries()]
                .sort((a, b) => b[1] - a[1])
                .slice(0, 4)
                .map(([g, n]) => `\`${groupName(g)}\` ${n}`)
                .join(", ") + (t.goals.size > 4 ? ", …" : ""),
        ]),
)}

## Goals by the lines only they reach

A goal's exclusive lines are the ones no other goal reaches: what the
core holds for that goal alone, as far as the tests show. "Reaches" is
every line the goal reaches, for scale.

${table(
    ["goal", "tests", "reaches", "exclusive", "where"],
    goals
        .map((g) => ({ g, where: exclusive.get(g.index) }))
        .map((r) => ({ ...r, n: sum(r.where) }))
        .sort((a, b) => b.n - a.n)
        .slice(0, 60)
        .map(({ g, where, n }) => [
            `\`${g.name}\``,
            g.tests,
            reach.get(g.index),
            n,
            top(where, 3),
        ]),
)}

## Functions no goal reaches

Reached by no test at all, or by unit tests only.

${table(
    ["function", "no test", "unit tests only"],
    [...byFn.values()]
        .filter((t) => t.none + t.unit > 0)
        .sort((a, b) => b.none + b.unit - (a.none + a.unit))
        .slice(0, 50)
        .map((t) => [`\`${t.file}:${t.line}\` \`${t.name}\``, t.none, t.unit]),
)}
`);

out.push(`## The sweeps

${table(
    ["test", "lines reached"],
    sweeps.map((t) => [`\`${t.id}\``, reached(t)]).sort((a, b) => b[1] - a[1]),
)}
`);

const text = out.join("\n");
if (process.argv.includes("--stdout")) process.stdout.write(text);
else {
    const file = path.join(repo, "docs/rare-code.md");
    fs.writeFileSync(file, text);
    console.error(path.relative(repo, file));
}
