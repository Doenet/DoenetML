#!/usr/bin/env node
// Counts the cells core's expected failures among the spec cases: the
// `yaml case` blocks of docs/principles/*.md and docs/tags/**/*.md, which
// the principle-cases runner runs on both cores. A case the cells core
// fails carries `expectedFailures: cells: { ref, reason }`.
//
//   node scripts/cells-markers.mjs                 counts now, as Markdown
//   node scripts/cells-markers.mjs --json          the same, as JSON
//   node scripts/cells-markers.mjs --history <f>   also append today's line
//                                                  to the JSON-lines file f,
//                                                  with the change since its
//                                                  last line
//   node scripts/cells-markers.mjs --backfill <n> --history <f>
//                                                  write f afresh from main's
//                                                  last commit of each of the
//                                                  last n days
//
// A marker is a to-do when its `ref` cites an issue (#1234) and nothing
// else, and an accepted divergence when it cites an ADR or a decision (a
// document section, "ADR 0021", "decided 2026-12-28"). Its cause is its ref, and for the
// catch-all refs (CATCH_ALL) also the diagnostic its reason names, or the
// kind of failure it describes.
//
// Each history line is one day: the date, the commit, the counts, and the
// keys (file and name) of the cases and of the cells markers, so the next
// line can say what was added and removed. The nightly "Cells markers"
// workflow keeps the file in the Actions cache and writes the summary to
// the job summary.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { parse as parseYaml } from "yaml";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const DIRS = ["docs/principles", "docs/tags"];
/** Refs many unrelated failures share: their cause is read from the reason. */
const CATCH_ALL = new Set(["#3163", "#3075"]);
const TOP = 15;

// ---- Reading the cases ------------------------------------------------------

/** The spec files at `commit`, or in the working tree when it is null. */
function specFiles(commit) {
    if (commit) {
        const out = execFileSync(
            "git",
            ["ls-tree", "-r", "--name-only", commit, "--", ...DIRS],
            { cwd: ROOT, encoding: "utf8" },
        );
        return out.split("\n").filter((f) => f.endsWith(".md"));
    }
    const walk = (dir) =>
        readdirSync(join(ROOT, dir), { withFileTypes: true }).flatMap((e) =>
            e.isDirectory()
                ? walk(join(dir, e.name))
                : e.name.endsWith(".md")
                  ? [join(dir, e.name)]
                  : [],
        );
    return DIRS.flatMap((d) => (existsSync(join(ROOT, d)) ? walk(d) : []));
}

function readSpec(file, commit) {
    return commit
        ? execFileSync("git", ["show", `${commit}:${file}`], {
              cwd: ROOT,
              encoding: "utf8",
              maxBuffer: 64 * 1024 * 1024,
          })
        : readFileSync(join(ROOT, file), "utf8");
}

/** Every `yaml case` block of `text`, parsed; one that doesn't parse is
 * left out (the runner reports it). */
function casesOf(text) {
    const cases = [];
    const lines = text.split("\n");
    for (let i = 0; i < lines.length; i++) {
        const open = /^(\s*)(`{3,}|~{3,})\s*yaml case\s*$/.exec(lines[i]);
        if (!open) continue;
        const fence = open[2];
        const body = [];
        i++;
        while (i < lines.length && lines[i].trim() !== fence)
            body.push(lines[i++]);
        try {
            const c = parseYaml(body.join("\n"));
            if (c && typeof c === "object") cases.push(c);
        } catch {
            // the runner reports a case that isn't valid YAML
        }
    }
    return cases;
}

/** The cases at `commit` (null: the working tree), each with its file. */
function readCases(commit) {
    return specFiles(commit).flatMap((file) =>
        casesOf(readSpec(file, commit)).map((c) => ({ file, case: c })),
    );
}

// ---- Counting ---------------------------------------------------------------

/** Whether a marker's ref records a deliberate divergence rather than work
 * to do: it cites an ADR, a document section or a decision ("decided" with
 * its date, as `#5170 (decided 2026-12-28)`). */
function isDivergence(ref) {
    return /ADR|§|\.md|decision|decided/i.test(ref);
}

/** The kind of failure a reason describes, for a catch-all ref. */
function causeOf(reason) {
    const code = /\b(cells-[a-z-]+|doenet-[ewi]\d{4}|[ewi]\d{4})\b/.exec(
        reason,
    );
    if (code) return code[1];
    const kinds = [
        [/unsupported tag|unknown tag/i, "unsupported tag"],
        [/unsupported attribute|is not supported on/i, "unsupported attribute"],
        [
            /refused|banned|can't be copied|cannot copy|uncopyable/i,
            "refused reference",
        ],
        [/unsupported|isn't supported|not supported/i, "unsupported"],
        [
            /(no|isn't a|not a) [`\w]* ?(prop|property)|has no prop/i,
            "missing property",
        ],
        [/no (warning|info|error|diagnostic)/i, "missing diagnostic"],
        [
            /marks|marked at|at the whole tag|at the <|not at/i,
            "diagnostic placement",
        ],
        [/drawn|shown|shows|hidden|hide/i, "what is shown"],
        [/drag|click|typing|request|change/i, "interaction"],
    ];
    for (const [re, name] of kinds) if (re.test(reason)) return name;
    return "other";
}

function keyOf(file, c) {
    return `${relative("docs", file)}#${c.name ?? ""}`;
}

function count(cases) {
    const markers = [];
    for (const { file, case: c } of cases) {
        const cells = c.expectedFailures?.cells;
        if (!cells) continue;
        const ref = String(cells.ref ?? "").trim();
        const reason = String(cells.reason ?? "").trim();
        const refs = ref.match(/#\d+/g) ?? [];
        const main = refs[0] ?? ref;
        const cause =
            CATCH_ALL.has(main) && !isDivergence(ref)
                ? `${main}: ${causeOf(reason)}`
                : isDivergence(ref)
                  ? ref
                  : main;
        markers.push({
            key: keyOf(file, c),
            kind: isDivergence(ref) ? "divergence" : "todo",
            cause,
        });
    }
    const byCause = new Map();
    for (const m of markers)
        byCause.set(m.cause, (byCause.get(m.cause) ?? 0) + 1);
    return {
        cases: cases.length,
        cells: markers.length,
        todo: markers.filter((m) => m.kind === "todo").length,
        divergence: markers.filter((m) => m.kind === "divergence").length,
        js: cases.filter(({ case: c }) => c.expectedFailures?.js).length,
        causes: [...byCause].sort(
            (a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1),
        ),
        caseKeys: cases.map(({ file, case: c }) => keyOf(file, c)),
        markerKeys: markers.map((m) => m.key),
    };
}

/** What changed from history line `prev` to counts `now`. */
function change(prev, now) {
    if (!prev) return null;
    const had = new Set(prev.caseKeys);
    const marked = new Set(prev.markerKeys);
    const markedNow = new Set(now.markerKeys);
    const newCases = now.caseKeys.filter((k) => !had.has(k));
    const newCasesSet = new Set(newCases);
    return {
        since: prev.date,
        newCases: newCases.length,
        newFailures: now.markerKeys.filter((k) => !marked.has(k)).length,
        newCaseFailures: now.markerKeys.filter((k) => newCasesSet.has(k))
            .length,
        removed: prev.markerKeys.filter((k) => !markedNow.has(k)).length,
        net: now.cells - prev.cells,
    };
}

// ---- History ----------------------------------------------------------------

function readHistory(file) {
    if (!file || !existsSync(file)) return [];
    return readFileSync(file, "utf8")
        .split("\n")
        .filter((l) => l.trim())
        .map((l) => JSON.parse(l));
}

function line(date, commit, counts) {
    const { causes, ...rest } = counts;
    return { date, commit, ...rest, causes: Object.fromEntries(causes) };
}

function git(args) {
    return execFileSync("git", args, { cwd: ROOT, encoding: "utf8" }).trim();
}

/** main's last commit of each of the last `days` days, oldest first. */
function dailyCommits(days, branch) {
    const out = [];
    for (let d = days - 1; d >= 0; d--) {
        const day = new Date(Date.now() - d * 86400000)
            .toISOString()
            .slice(0, 10);
        const commit = git([
            "rev-list",
            "-1",
            `--before=${day}T23:59:59Z`,
            branch,
        ]);
        if (commit) out.push([day, commit]);
    }
    return out;
}

// ---- Report -----------------------------------------------------------------

function markdown(counts, delta, date, commit) {
    const out = [];
    out.push(
        `## Cells markers, ${date}${commit ? ` (${commit.slice(0, 8)})` : ""}`,
    );
    out.push("");
    out.push(
        `**${counts.cells}** cases the cells core fails, of ${counts.cases}: ` +
            `${counts.todo} to do, ${counts.divergence} accepted divergences. ` +
            `(The JavaScript core: ${counts.js}.)`,
    );
    if (delta) {
        const sign = delta.net > 0 ? "+" : "";
        out.push("");
        out.push(
            `Since ${delta.since}: ${sign}${delta.net} net; ${delta.newCases} new cases ` +
                `(${delta.newCaseFailures} of them failing on cells), ` +
                `${delta.newFailures} markers added, ${delta.removed} removed.`,
        );
    }
    out.push("");
    out.push(`| Cause | Markers |`);
    out.push(`|---|---|`);
    for (const [cause, n] of counts.causes.slice(0, TOP))
        out.push(`| ${cause} | ${n} |`);
    return out.join("\n");
}

// ---- Main -------------------------------------------------------------------

function arg(name) {
    const i = process.argv.indexOf(`--${name}`);
    return i < 0 ? undefined : process.argv[i + 1];
}

const historyFile = arg("history");
const today = new Date().toISOString().slice(0, 10);

if (arg("backfill")) {
    if (!historyFile) throw Error("--backfill needs --history <file>");
    const lines = [];
    for (const [day, commit] of dailyCommits(
        Number(arg("backfill")),
        arg("branch") ?? "HEAD",
    )) {
        lines.push(line(day, commit, count(readCases(commit))));
    }
    writeFileSync(
        historyFile,
        lines.map((l) => JSON.stringify(l)).join("\n") + "\n",
    );
    const last = lines[lines.length - 1];
    const prev = lines[lines.length - 2];
    console.log(
        markdown(
            { ...last, causes: Object.entries(last.causes) },
            change(prev, last),
            last.date,
            last.commit,
        ),
    );
    console.log("");
    console.log("| Date | Cells markers | To do | Divergences | Cases |");
    console.log("|---|---|---|---|---|");
    for (const l of lines)
        console.log(
            `| ${l.date} | ${l.cells} | ${l.todo} | ${l.divergence} | ${l.cases} |`,
        );
} else {
    let commit = null;
    try {
        commit = git(["rev-parse", "HEAD"]);
    } catch {
        // not a git checkout: counted all the same
    }
    const counts = count(readCases(null));
    const history = readHistory(historyFile);
    const prev = history.filter((l) => l.date !== today).at(-1);
    const delta = change(prev, counts);
    if (historyFile) {
        // One line a day: a second run the same day replaces the first.
        const kept = history.filter((l) => l.date !== today);
        kept.push(line(today, commit, counts));
        writeFileSync(
            historyFile,
            kept.map((l) => JSON.stringify(l)).join("\n") + "\n",
        );
    }
    if (process.argv.includes("--json")) {
        const { caseKeys, markerKeys, ...shown } = counts;
        console.log(
            JSON.stringify(
                { date: today, commit, ...shown, change: delta },
                null,
                2,
            ),
        );
    } else {
        console.log(markdown(counts, delta, today, commit));
    }
}
