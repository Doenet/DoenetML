#!/usr/bin/env node
/**
 * Reads what `./measure.mjs` wrote and says how much of the cells wasm the
 * documents use, in bytes of the shipped file: `report.md` in the run's folder,
 * and `summary.json`, the few numbers to compare between builds.
 *
 *     node wasm-use/report.mjs [run]
 *
 * `docs` and `fixtures` are the sample of ordinary documents; `cypress` and
 * `spec` are counted apart, as they are written to reach rare features.
 *
 * A function counts whole once any of it has run, so use is overstated; and
 * a function inlined into its callers counts in each of them.
 */
import fs from "node:fs";
import path from "node:path";
import { brotliCompressSync, constants, inflateSync } from "node:zlib";
import { functions, sections } from "./wasm.mjs";
import { FEATURES, kindOfUnused, moduleOf } from "./groups.mjs";

const base = path.resolve(import.meta.dirname, "../.bench/wasm-use");
const run =
    process.argv[2] ??
    fs
        .readdirSync(base)
        .filter((f) => f.startsWith("run-"))
        .sort()
        .at(-1);
const out = path.join(base, run);
const wasm = fs.readFileSync(path.join(base, "build/named.wasm"));
const fns = functions(wasm);
const size = fns.map((f) => f.end - f.start);
const total = size.reduce((a, b) => a + b, 0);
const data = sections(wasm).find((s) => s.id === 11);
const dataBytes = data.end - data.start;
/** A page's stages (`use.run.ts`); the later ones no page does. */
const PAGE_STAGES = 6;
const STAGES = ["load", "first", "more", "submit", "save", "host"];

function read(group) {
    const file = path.join(out, `${group}.jsonl`);
    if (!fs.existsSync(file)) return [];
    const sources = new Map(
        JSON.parse(
            fs.readFileSync(path.join(out, `${group}-docs.json`), "utf8"),
        ).map((d) => [d.key, d.doenetML]),
    );
    return fs
        .readFileSync(file, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line))
        .filter((r) => r.stages)
        .map(({ stages, ...r }) => ({
            ...r,
            group,
            source: sources.get(r.key) ?? "",
            stage: inflateSync(Buffer.from(stages, "base64")),
        }));
}

const groups = Object.fromEntries(
    ["docs", "fixtures", "cypress", "spec"].map((g) => [g, read(g)]),
);
const ordinary = [...groups.docs, ...groups.fixtures];

/** Brotli 11 of the functions `keep` picks, put together in the file's
 * order: an estimate, as a file of its own would also have its tables. */
function brotli(keep) {
    const bytes = Buffer.concat(
        fns.filter((_, i) => keep(i)).map((f) => wasm.subarray(f.start, f.end)),
    );
    return brotliCompressSync(bytes, {
        params: {
            [constants.BROTLI_PARAM_QUALITY]: 11,
            [constants.BROTLI_PARAM_LGWIN]: 24,
            [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length,
        },
    }).length;
}
const bytesOf = (keep) => size.reduce((a, s, i) => a + (keep(i) ? s : 0), 0);
const countOf = (keep) => size.reduce((a, _, i) => a + (keep(i) ? 1 : 0), 0);
const kb = (n) => (n / 1000).toLocaleString("en", { maximumFractionDigits: 0 });
const pct = (n, of = total) => `${((100 * n) / of).toFixed(1)}%`;
const ran = (r, i, last = PAGE_STAGES) => r.stage[i] > 0 && r.stage[i] <= last;

/** For each function, how many of `records` run it, to stage `last`. */
function counts(records, last) {
    const n = new Uint32Array(fns.length);
    for (const r of records)
        for (let i = 0; i < n.length; i++) if (ran(r, i, last)) n[i]++;
    return n;
}
const quantile = (xs, q) => {
    const s = [...xs].sort((a, b) => a - b);
    return s[Math.min(s.length - 1, Math.round(q * (s.length - 1)))];
};
const lines = [];
const say = (...l) => lines.push(...l);
const table = (head, rows) =>
    say(
        "",
        `| ${head.join(" | ")} |`,
        `|${head.map(() => "---").join("|")}|`,
        ...rows.map((r) => `| ${r.join(" | ")} |`),
        "",
    );

const summary = {
    functions: fns.length,
    codeBytes: total,
    codeBrotli: brotli(() => true),
    dataBytes,
    documents: ordinary.length,
};
say(
    "# How much of the cells wasm documents use",
    "",
    `The code: ${fns.length} functions, ${kb(total)} kB (${kb(summary.codeBrotli)} kB at brotli 11); beside it ${kb(dataBytes)} kB of constant data, which every document loads. Ordinary documents: ${ordinary.length}.`,
);

// ---- What one document uses ------------------------------------------------
say("", "## What one document uses", "");
say("kB of code, and the share of it: to the first view, and in all.");
const used = (r, last) => bytesOf((i) => ran(r, i, last));
const spread = {};
for (const [name, records] of [
    ["ordinary", ordinary],
    ...Object.entries(groups),
]) {
    if (!records.length) continue;
    spread[name] = Object.fromEntries(
        [
            ["load", 1],
            ["all", PAGE_STAGES],
        ].map(([k, last]) => {
            const u = records.map((r) => used(r, last));
            return [
                k,
                {
                    p10: quantile(u, 0.1),
                    median: quantile(u, 0.5),
                    p90: quantile(u, 0.9),
                    largest: quantile(u, 1),
                },
            ];
        }),
    );
}
summary.perDocument = spread.ordinary;
table(
    ["documents", "n", "", "10th", "median", "90th", "largest"],
    Object.entries(spread).flatMap(([name, s]) =>
        ["load", "all"].map((k) => [
            name,
            (groups[name] ?? ordinary).length,
            k,
            ...["p10", "median", "p90", "largest"].map(
                (q) => `${kb(s[k][q])} (${pct(s[k][q])})`,
            ),
        ]),
    ),
);
say("What each stage adds, of the documents where it does anything:");
table(
    ["stage", "documents", "median kB", "90th kB"],
    STAGES.map((name, s) => {
        const added = ordinary
            .map((r) => bytesOf((i) => r.stage[i] === s + 1))
            .filter((b) => b > 0);
        return [
            name,
            added.length,
            ...[0.5, 0.9].map((q) =>
                added.length ? kb(quantile(added, q)) : "–",
            ),
        ];
    }),
);
say("The larger documents, each alone:");
table(
    ["document", "load", "all"],
    groups.fixtures
        .map((r) => [r.key, used(r, 1), used(r, PAGE_STAGES)])
        .sort((a, b) => b[2] - a[2])
        .map(([k, a, b]) => [
            k,
            `${kb(a)} (${pct(a)})`,
            `${kb(b)} (${pct(b)})`,
        ]),
);

// ---- The common core -------------------------------------------------------
const n = counts(ordinary, PAGE_STAGES);
const nLoad = counts(ordinary, 1);
say(
    "## The common core",
    "",
    "The functions that at least so many of the ordinary documents run:",
);
summary.commonCore = {};
table(
    [
        "run by",
        "functions",
        "kB",
        "brotli kB",
        "share",
        "to the first view: kB",
    ],
    [1, 0.99, 0.9, 0.5, 0.1, 0.01, 0].map((t) => {
        const least = Math.max(1, Math.ceil(t * ordinary.length));
        const keep = (i) => n[i] >= least;
        const b = bytesOf(keep);
        const label =
            t === 1 ? "every one" : t === 0 ? "any" : `${Math.round(t * 100)}%`;
        const br = brotli(keep);
        summary.commonCore[label] = { bytes: b, brotli: br };
        return [
            label,
            countOf(keep),
            kb(b),
            kb(br),
            pct(b),
            kb(bytesOf((i) => nLoad[i] >= least)),
        ];
    }),
);

// ---- What nothing runs -----------------------------------------------------
const nCypress = counts(groups.cypress, PAGE_STAGES);
const nSpec = counts(groups.spec, PAGE_STAGES);
const nAny = counts([...ordinary, ...groups.cypress, ...groups.spec], 99);
const unused = (i) => nAny[i] === 0;
say("## What ordinary documents never run", "");
table(
    ["", "functions", "kB", "share"],
    [
        ["no ordinary document", (i) => !n[i]],
        ["… but a test page (`cypress`) does", (i) => !n[i] && nCypress[i]],
        [
            "… but a spec case's document does",
            (i) => !n[i] && !nCypress[i] && nSpec[i],
        ],
        [
            "… only a spec case's own steps, or the editor's analysis",
            (i) => !n[i] && !nCypress[i] && !nSpec[i] && nAny[i],
        ],
        ["nothing here", unused],
    ].map(([label, keep]) => [
        label,
        countOf(keep),
        kb(bytesOf(keep)),
        pct(bytesOf(keep)),
    ]),
);
summary.unusedByOrdinary = bytesOf((i) => !n[i]);
summary.unusedByAll = bytesOf(unused);
say("What nothing here runs, by what it looks to be, from its name:");
function byGroup(keep, groupOf) {
    const m = new Map();
    size.forEach((s, i) => {
        if (!keep(i)) return;
        const g = groupOf(i);
        const e = m.get(g) ?? { bytes: 0, n: 0 };
        e.bytes += s;
        e.n++;
        m.set(g, e);
    });
    return [...m].sort(([, a], [, b]) => b.bytes - a.bytes);
}
table(
    ["kind", "functions", "kB"],
    byGroup(unused, (i) => kindOfUnused(fns[i].name)).map(([k, e]) => [
        k,
        e.n,
        kb(e.bytes),
    ]),
);

// ---- By module -------------------------------------------------------------
say(
    "## By source module",
    "",
    "kB, and how much of it the documents reach. A generic function of a library counts with the module named in its types, if one is.",
);
const core90 = (i) => n[i] >= 0.9 * ordinary.length;
table(
    ["module", "all", "90% run", "some run", "no ordinary document", "nothing"],
    byGroup(
        () => true,
        (i) => moduleOf(fns[i].name),
    )
        .filter(([, e]) => e.bytes > 20000)
        .map(([m, e]) => {
            const mine = (i) => moduleOf(fns[i].name) === m;
            return [
                m,
                kb(e.bytes),
                kb(bytesOf((i) => mine(i) && core90(i))),
                kb(bytesOf((i) => mine(i) && n[i] && !core90(i))),
                kb(bytesOf((i) => mine(i) && !n[i] && !unused(i))),
                kb(bytesOf((i) => mine(i) && unused(i))),
            ];
        }),
);

// ---- By feature ------------------------------------------------------------
// A function is a feature's when at least 95% of the documents that run it
// have the feature, and of several such features, the one it is run most
// closely with (by overlap over union).
const has = FEATURES.map(([, test]) =>
    ordinary.map((r) => test(r.tags ?? [], r.source, r) === true),
);
const featureN = has.map((h) => h.filter(Boolean).length);
const feature = new Int16Array(fns.length).fill(-1);
{
    const together = FEATURES.map(() => new Uint32Array(fns.length));
    ordinary.forEach((r, d) => {
        const mine = FEATURES.map((_, f) => f).filter((f) => has[f][d]);
        for (let i = 0; i < fns.length; i++)
            if (ran(r, i)) for (const f of mine) together[f][i]++;
    });
    for (let i = 0; i < fns.length; i++) {
        if (!n[i] || core90(i)) continue;
        let best = 0;
        FEATURES.forEach((_, f) => {
            const both = together[f][i];
            if (both < 0.95 * n[i]) return;
            const closeness = both / (n[i] + featureN[f] - both);
            if (closeness > best) {
                best = closeness;
                feature[i] = f;
            }
        });
    }
}
say(
    "## By feature",
    "",
    "What is run by some ordinary documents but not by 90%: a function is a feature's when 95% of the documents that run it have the feature. “Typical” is what at least half of the feature's documents run.",
);
table(
    [
        "feature",
        "its documents",
        "kB",
        "of it typical",
        "kB run by one document only",
    ],
    [...FEATURES.map(([name], f) => [name, f]), ["no one feature", -1]]
        .map(([name, f]) => {
            const mine = (i) => feature[i] === f && n[i] > 0 && !core90(i);
            return [
                bytesOf(mine),
                [
                    name,
                    f < 0
                        ? "–"
                        : `${featureN[f]} (${pct(featureN[f], ordinary.length)})`,
                    kb(bytesOf(mine)),
                    f < 0
                        ? "–"
                        : kb(
                              bytesOf(
                                  (i) => mine(i) && n[i] >= featureN[f] / 2,
                              ),
                          ),
                    kb(bytesOf((i) => mine(i) && n[i] === 1)),
                ],
            ];
        })
        .sort(([a], [b]) => b - a)
        .map(([, row]) => row),
);

// ---- A split ---------------------------------------------------------------
/** The functions of a first part that serves `share` of `records`: the
 * smaller of two searches' finds, so a smaller one may exist. */
function firstPart(records, share, last) {
    const serve = Math.ceil(share * records.length);
    const runs = records.map((r) => {
        const list = [];
        for (let i = 0; i < fns.length; i++) if (ran(r, i, last)) list.push(i);
        return list;
    });
    // By use: the functions that at least so many documents run, for the
    // most that still serves enough documents.
    const uses = new Uint32Array(fns.length);
    for (const list of runs) for (const i of list) uses[i]++;
    const rarest = runs.map((list) =>
        list.reduce((least, i) => Math.min(least, uses[i]), Infinity),
    );
    const least = [...rarest].sort((x, y) => y - x)[serve - 1];
    const byUse = Uint8Array.from(uses, (u) => (u >= least ? 1 : 0));
    // By document: each time, the document that adds the fewest bytes.
    const byDocument = new Uint8Array(fns.length);
    const cost = runs.map((list) => list.reduce((sum, i) => sum + size[i], 0));
    const users = fns.map(() => []);
    runs.forEach((list, d) => list.forEach((i) => users[i].push(d)));
    const left = new Set(records.keys());
    for (let k = serve; k > 0; k--) {
        let d = -1;
        for (const e of left) if (d < 0 || cost[e] < cost[d]) d = e;
        left.delete(d);
        for (const i of runs[d])
            if (!byDocument[i]) {
                byDocument[i] = 1;
                for (const e of users[i]) cost[e] -= size[i];
            }
    }
    const weigh = (part) => bytesOf((i) => part[i] === 1);
    return weigh(byUse) < weigh(byDocument) ? byUse : byDocument;
}
const needsMore = (records, part, last) =>
    records.filter((r) => size.some((_, i) => !part[i] && ran(r, i, last)))
        .length / records.length;
say(
    "## A split",
    "",
    "A first part, of whole functions, that serves so many of the ordinary documents, and how often the second would be fetched: by the documents it was chosen on, by ones it wasn't (chosen on half, tried on the other half, both ways), by the fixtures and by the test pages. Data stays in the first part, and isn't counted.",
);
summary.split = {};
const halves = [0, 1].map((h) => ordinary.filter((_, d) => d % 2 === h));
const rows = [];
for (const [what, last] of [
    ["the load", 1],
    ["all use", PAGE_STAGES],
])
    for (const share of [0.5, 0.9, 0.99]) {
        const part = firstPart(ordinary, share, last);
        const keep = (i) => part[i] === 1;
        const fresh = halves.map((h, k) =>
            needsMore(halves[1 - k], firstPart(h, share, last), last),
        );
        const b = bytesOf(keep);
        const br = brotli(keep);
        summary.split[`${what} ${share * 100}%`] = { bytes: b, brotli: br };
        rows.push([
            `${what}, ${share * 100}%`,
            kb(b),
            kb(br),
            pct(br, summary.codeBrotli),
            pct(needsMore(ordinary, part, last), 1),
            pct((fresh[0] + fresh[1]) / 2, 1),
            pct(needsMore(groups.fixtures, part, last), 1),
            pct(needsMore(groups.cypress, part, last), 1),
        ]);
    }
table(
    [
        "serves",
        "kB",
        "brotli kB",
        "of the brotli",
        "second part: chosen on",
        "new documents",
        "fixtures",
        "test pages",
    ],
    rows,
);

say(
    "What the documents lack, to the first view, if the first part is the functions that at least so many of them run:",
);
{
    const rows = [0.5, 0.1, 0.01].map((t) => {
        const keep = (i) => nLoad[i] >= t * ordinary.length;
        const lacks = ordinary
            .map((r) => bytesOf((i) => !keep(i) && ran(r, i, 1)))
            .filter((b) => b > 0);
        return [
            `${t * 100}%`,
            kb(bytesOf(keep)),
            kb(brotli(keep)),
            pct(lacks.length, ordinary.length),
            ...[0.5, 0.9, 1].map((q) => (quantile(lacks, q) / 1000).toFixed(1)),
        ];
    });
    table(
        [
            "run by",
            "kB",
            "brotli kB",
            "documents lacking some",
            "median kB lacked",
            "90th",
            "largest",
        ],
        rows,
    );
}

// ---- Lists -----------------------------------------------------------------
const largest = (keep, k) =>
    size
        .map((s, i) => [s, i])
        .filter(([, i]) => keep(i))
        .sort(([a], [b]) => b - a)
        .slice(0, k)
        .map(([s, i]) => [s, n[i], `\`${short(fns[i].name)}\``]);
const short = (name = "?") =>
    name
        .replace(/\[[0-9a-f]{12,}\]/g, "")
        .replaceAll("|", "\\|")
        .slice(0, 160);
say("## The largest functions");
say("", "That ordinary documents run (bytes, documents):");
table(
    ["bytes", "documents", "function"],
    largest((i) => n[i] > 0, 25),
);
say("That nothing here runs:");
table(["bytes", "documents", "function"], largest(unused, 40));

fs.writeFileSync(path.join(out, "report.md"), lines.join("\n"));
fs.writeFileSync(
    path.join(out, "summary.json"),
    JSON.stringify(summary, null, 4) + "\n",
);
fs.writeFileSync(
    path.join(out, "unused.tsv"),
    size
        .map((s, i) => [s, i])
        .filter(([, i]) => unused(i))
        .sort(([a], [b]) => b - a)
        .map(
            ([s, i]) =>
                `${s}\t${kindOfUnused(fns[i].name)}\t${moduleOf(fns[i].name)}\t${fns[i].name}\n`,
        )
        .join(""),
);
console.log(lines.join("\n"));
