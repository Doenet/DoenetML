#!/usr/bin/env node
// Which code few tests reach, and what the engine's code is there for:
// reads results/coverage/matrix.json.gz (scripts/coverage-matrix.mjs) and
// the capabilities kept by hand in scripts/capabilities.mjs, and writes
// docs/rare-code.md and docs/capabilities.md.
//
// Usage: node scripts/coverage-report.mjs [--stdout]

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";
import capabilities from "./capabilities.mjs";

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

/**
 * A component's definition: a file in one of the families under
 * `components/`. It is reached by its own spec and little else whatever
 * the engine is like, so its lines are not classified; only its size is
 * reported. The files directly in `components/` are the declaration
 * language, which is engine.
 */
const isDefinition = (file) => /^components\/[^/]+\//.test(file);

/** Files with fewer lines than this have no row of their own in the tree. */
const SMALL = 40;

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
/** Every engine folder and file, by path; a folder ends in `/`. */
const byPath = new Map();
const definitions = new Map();
const byFn = new Map();
const exclusive = new Map(goals.map((g) => [g.index, new Map()]));
const reach = new Map(groupList.map((g) => [g.index, 0]));
let all = 0;

const ancestors = (file) => {
    const parts = file.split("/");
    const paths = [file];
    for (let i = parts.length - 1; i > 0; i--)
        paths.push(parts.slice(0, i).join("/") + "/");
    return paths;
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
        if (isDefinition(file)) {
            definitions.set(file, (definitions.get(file) ?? 0) + 1);
            continue;
        }
        all++;
        total[cls]++;
        for (const p of ancestors(file)) bump(byPath, p, cls);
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

/** The engine as a tree: a folder's row, then its folders and files. */
const shareOf = (t) => t.rare / t.total;
const row = (p, t) => {
    const depth = p.replace(/\/$/, "").split("/").length - 1;
    const name = p.endsWith("/") ? `**\`${p}\`**` : `\`${p}\``;
    return [
        "&nbsp;&nbsp;".repeat(depth) + name,
        t.total,
        pct(t.none, t.total),
        pct(t.unit + t.sweep, t.total),
        pct(t.rare, t.total),
        pct(t.some, t.total),
        pct(t.many, t.total),
    ];
};
function tree(folder) {
    const children = [...byPath.entries()].filter(([p]) => {
        if (p === folder || !p.startsWith(folder)) return false;
        const rest = p.slice(folder.length).replace(/\/$/, "");
        return !rest.includes("/");
    });
    const rows = [];
    for (const [p, t] of children.sort(
        (a, b) => shareOf(b[1]) - shareOf(a[1]),
    )) {
        if (p.endsWith("/")) rows.push(row(p, t), ...tree(p));
        else if (t.total >= SMALL) rows.push(row(p, t));
    }
    return rows;
}
const definitionLines = sum(definitions);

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

A component's definition (a file in a family under \`components/\`:
\`geometry/\`, \`values\/\`, ...) is left out as well: ${definitionLines} lines in
${definitions.size} files. Its own spec reaches it and little else does, whatever the
engine is like, so its lines say nothing here; the specs are still goals,
and the last table gives the definitions' sizes. What is classified is
the engine: ${all} lines.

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

## The engine, by folder and file

Each row's lines, and the share of them in each band. Within a folder,
the rows are ordered by rare share, highest first; a folder's row counts
everything under it. A file of fewer than ${SMALL} lines has no row of its
own.

${table(
    [
        "path",
        "lines",
        "no test",
        "unit or sweep only",
        "rare",
        `${RARE + 1} to 10`,
        "over 10",
    ],
    tree(""),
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

A goal's exclusive lines are the engine lines no other goal reaches: what
the engine holds for that goal alone, as far as the tests show. "Reaches"
is every engine line the goal reaches, for scale.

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

out.push(`## The largest component definitions

Not classified above, but a definition's size is the cost of its
component outside the engine, and a large one is a component the
declaration language does not express compactly.

${table(
    ["definition", "lines"],
    [...definitions.entries()]
        .sort((a, b) => b[1] - a[1])
        .slice(0, 30)
        .map(([f, n]) => [`\`${f}\``, n]),
)}
`);

// ---- Capabilities ----------------------------------------------------

/** A goal asks for a capability when it reaches this many of its lines
 * beyond the common path (or all of them, where there are fewer). */
const DEMAND = 10;
/** A line outside every capability runs for one when the goals that reach
 * it and the goals that ask for the capability overlap this much (the
 * size of the intersection over the size of the union). */
const BEHIND = 0.5;

const half = goals.length / 2;
/** Reached by at least half the goals: what a document runs whatever it
 * asks for. */
const isCommon = (line) => line.goals.size >= half;

/** Every classified line: the engine's, as the tallies above count them. */
function* engineLines() {
    for (const [file, f] of files) {
        if (isDefinition(file)) continue;
        for (const [n, line] of f.lines) {
            if (classOf(line) === "none" && fnOf(f, n)?.constant) continue;
            yield [file, n, line];
        }
    }
}

/** Which capability declares each line: `file:line` -> its index. */
const declaredBy = new Map();
const caps = capabilities.map((c, index) => ({
    ...c,
    index,
    common: 0,
    particular: 0,
    unreached: 0,
    behind: 0,
    behindWhere: new Map(),
    demand: new Map(),
    demanders: new Set(),
}));
for (const cap of caps) {
    for (const entry of cap.entries) {
        const [where, fn] = entry.split("::");
        for (const [file, f] of files) {
            if (where.endsWith("/") ? !file.startsWith(where) : file !== where)
                continue;
            for (const n of f.lines.keys()) {
                if (fn && fnOf(f, n)?.name !== fn) continue;
                declaredBy.set(`${file}:${n}`, cap.index);
            }
        }
    }
}
for (const [file, n, line] of engineLines()) {
    const c = declaredBy.get(`${file}:${n}`);
    if (c === undefined) continue;
    const cap = caps[c];
    if (line.goals.size === 0) cap.unreached++;
    else if (isCommon(line)) cap.common++;
    else {
        cap.particular++;
        for (const g of line.goals)
            cap.demand.set(g, (cap.demand.get(g) ?? 0) + 1);
    }
}
for (const cap of caps) {
    const need = Math.min(DEMAND, cap.particular);
    for (const [g, n] of cap.demand)
        if (need > 0 && n >= need) cap.demanders.add(g);
}

/** The capability whose demanders best match a set of goals, if any does
 * well enough; by the set's signature, since many lines share one. */
const nearest = new Map();
function nearestTo(goalSet, signature) {
    let found = nearest.get(signature);
    if (found !== undefined) return found;
    found = { cap: null, score: 0 };
    for (const cap of caps) {
        if (!cap.demanders.size) continue;
        let both = 0;
        for (const g of goalSet) if (cap.demanders.has(g)) both++;
        const score = both / (goalSet.size + cap.demanders.size - both);
        if (score > found.score) found = { cap, score };
    }
    nearest.set(signature, found);
    return found;
}

const split = { declared: 0, behind: 0, shared: 0, unexplained: 0, none: 0 };
const clusters = new Map();
const unexplainedIn = new Map();
for (const [file, n, line] of engineLines()) {
    if (declaredBy.has(`${file}:${n}`)) split.declared++;
    else if (line.goals.size === 0) split.none++;
    else if (isCommon(line)) split.shared++;
    else {
        const signature = [...line.goals].sort((a, b) => a - b).join(",");
        const near = nearestTo(line.goals, signature);
        if (near.score >= BEHIND) {
            split.behind++;
            near.cap.behind++;
            near.cap.behindWhere.set(
                file,
                (near.cap.behindWhere.get(file) ?? 0) + 1,
            );
        } else {
            split.unexplained++;
            let c = clusters.get(signature);
            if (!c)
                clusters.set(
                    signature,
                    (c = {
                        goals: [...line.goals],
                        lines: 0,
                        where: new Map(),
                        near,
                    }),
                );
            c.lines++;
            c.where.set(file, (c.where.get(file) ?? 0) + 1);
            unexplainedIn.set(file, (unexplainedIn.get(file) ?? 0) + 1);
        }
    }
}

const names = (indices, n) => {
    const list = [...indices].map(groupName).sort();
    return (
        list
            .slice(0, n)
            .map((g) => `\`${g}\``)
            .join(", ") + (list.length > n ? `, … (${list.length})` : "")
    );
};
const own = (cap) => cap.particular + cap.behind;
const perDemander = (cap) =>
    cap.demanders.size ? own(cap) / cap.demanders.size : 0;

/** For each goal, the capabilities at most this many goals ask for. */
const FEW = 3;
const soleCost = new Map();
for (const cap of caps) {
    if (!cap.demanders.size || cap.demanders.size > FEW) continue;
    for (const g of cap.demanders) {
        let t = soleCost.get(g);
        if (!t) soleCost.set(g, (t = { lines: 0, caps: [] }));
        t.lines += own(cap) / cap.demanders.size;
        t.caps.push(cap.name);
    }
}

const capsText = `# Capabilities

What the engine's code is there for, and which tests ask for it:
generated by \`scripts/coverage-report.mjs\` from the capabilities listed
by hand in \`scripts/capabilities.mjs\` and a coverage run of every test at
\`${matrix.commit}\`${matrix.dirty ? " with uncommitted changes" : ""}. Regenerate it with \`npm run coverage\`; do not edit
it. To change a capability, edit \`scripts/capabilities.mjs\`.
\`docs/rare-code.md\` is the same run by folder and file, and says what a
goal, a sweep and the engine are.

## How to read it

A **capability** is something a document may ask of the engine, named by
the files and functions that exist for it (its *declared* lines). The
report splits a capability's declared lines by who reaches them:

- **common**: at least half of the ${goals.length} goals. This is what a document runs
  whatever it asks for: a guard, or a mechanism every document goes
  through. Coverage cannot say what needs these lines; turning the
  mechanism off (\`LoadOptions\`) or stubbing it can.
- **particular**: fewer than half. A goal **asks for** the capability when
  it reaches ${DEMAND} of these (or all of them, where there are fewer).
- **unreached**: no goal.

A line outside every capability is **behind** one when the goals that
reach it are mostly the goals that ask for that capability (their overlap
is at least ${BEHIND} of their union). It was not written down as that
capability's, but it runs when the capability is asked for and not
otherwise.

A capability's **own** lines are its particular lines and the lines
behind it, and **per goal** is those over the goals that ask for it: the
engine code the capability costs for each purpose it serves. A high
number is heavy machinery for few purposes. A capability every document
asks for has a low one whatever its size, and its cost is its common
lines.

This is correlation over the tests there are. A capability with one thin
test looks cheap and little asked for; a goal whose documents happen to
use a capability counts as asking for it.

## Where the engine's lines fall

${table(
    ["lines", "", "share"],
    [
        ["declared by a capability", split.declared, pct(split.declared, all)],
        ["behind a capability", split.behind, pct(split.behind, all)],
        [
            "shared: outside every capability, reached by at least half the goals",
            split.shared,
            pct(split.shared, all),
        ],
        [
            "unexplained: outside every capability, reached by fewer, behind none",
            split.unexplained,
            pct(split.unexplained, all),
        ],
        [
            "outside every capability, reached by no goal",
            split.none,
            pct(split.none, all),
        ],
        ["**all**", all, ""],
    ],
)}

## Capabilities by what each costs per goal

${table(
    [
        "capability",
        "asked for by",
        "common",
        "particular",
        "unreached",
        "behind",
        "per goal",
    ],
    [...caps]
        .sort((a, b) => perDemander(b) - perDemander(a))
        .map((c) => [
            c.name,
            c.demanders.size,
            c.common,
            c.particular,
            c.unreached,
            c.behind,
            c.demanders.size ? perDemander(c).toFixed(0) : "",
        ]),
)}

## What each capability is

${table(
    ["capability", "what", "asked for by", "lines behind it"],
    caps.map((c) => [
        c.name,
        c.what,
        c.demanders.size ? names(c.demanders, 6) : "no goal",
        top(c.behindWhere, 3),
    ]),
)}

## Goals by the capabilities few others ask for

A capability at most ${FEW} goals ask for, with its own lines shared among
them: what the engine holds for this goal that little else uses.

${table(
    ["goal", "lines", "capabilities"],
    [...soleCost.entries()]
        .sort((a, b) => b[1].lines - a[1].lines)
        .map(([g, t]) => [
            `\`${groupName(g)}\``,
            t.lines.toFixed(0),
            t.caps.join(", "),
        ]),
)}

## Unexplained code

Lines outside every capability that fewer than half the goals reach and
that are behind no capability. First by file:

${table(
    ["file", "unexplained lines"],
    [...unexplainedIn.entries()]
        .sort((a, b) => b[1] - a[1])
        .slice(0, 20)
        .map(([f, n]) => [`\`${f}\``, n]),
)}

Then grouped by exactly which goals reach them.
A large group is a purpose \`scripts/capabilities.mjs\` does not name yet,
or a capability that should be split. "Nearest" is the capability whose
goals overlap the group's most.

${table(
    ["lines", "reached by", "where", "nearest"],
    [...clusters.values()]
        .sort((a, b) => b.lines - a.lines)
        .slice(0, 40)
        .map((c) => [
            c.lines,
            names(c.goals, 4),
            top(c.where, 3),
            c.near.cap ? `${c.near.cap.name} ${c.near.score.toFixed(2)}` : "",
        ]),
)}
`;

const reports = [
    ["docs/rare-code.md", out.join("\n")],
    ["docs/capabilities.md", capsText],
];
if (process.argv.includes("--stdout"))
    for (const [, text] of reports) process.stdout.write(text);
else
    for (const [file, text] of reports) {
        fs.writeFileSync(path.join(repo, file), text);
        console.error(file);
    }
