#!/usr/bin/env node
// Checks scripts/test-inventory.mjs against the tracked files, and that
// docs/TEST_INVENTORY.md is what it generates.
//
//   node scripts/check-test-inventory.mjs           check (CI)
//   node scripts/check-test-inventory.mjs --write   regenerate the page
//
// It fails when:
// - a file that looks like a test, benchmark or check (`CANDIDATES`) belongs
//   to no kind: a new kind, or a new place for an old one;
// - two kinds claim the same file, other than a fallback;
// - a kind's glob matches no tracked file: it moved or is gone;
// - a kind that doesn't gate CI doesn't say why;
// - an overlap names a kind that doesn't exist;
// - the page is out of date.

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
    CANDIDATES,
    CANDIDATES_EXCLUDE,
    CATEGORIES,
    KINDS,
    OVERLAPS,
    PENDING,
} from "./test-inventory.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const PAGE = "docs/TEST_INVENTORY.md";
const REPO = "https://github.com/Doenet/DoenetML";

/** A glob as a regular expression over a repository-relative path:
 * `**` crosses folders, `*` and `?` don't, `{a,b}` is a choice. */
export function globToRegExp(glob) {
    let re = "";
    for (let i = 0; i < glob.length; i++) {
        const c = glob[i];
        if (c === "*" && glob[i + 1] === "*") {
            if (glob[i + 2] === "/") {
                re += "(?:.*/)?";
                i += 2;
            } else {
                re += ".*";
                i += 1;
            }
        } else if (c === "*") re += "[^/]*";
        else if (c === "?") re += "[^/]";
        else if (c === "{") re += "(?:";
        else if (c === "}") re += ")";
        else if (c === ",") re += "|";
        else re += c.replace(/[.+^$()|[\]\\]/g, "\\$&");
    }
    return new RegExp(`^${re}$`);
}

const matcher = (globs = []) => {
    const res = globs.map(globToRegExp);
    return (path) => res.some((re) => re.test(path));
};

function trackedFiles() {
    return execFileSync("git", ["ls-files", "-z"], {
        cwd: ROOT,
        encoding: "utf8",
        maxBuffer: 1 << 28,
    })
        .split("\0")
        .filter(Boolean);
}

export function check(files) {
    const errors = [];
    const ids = new Set();
    const categories = new Set(CATEGORIES.map((c) => c.id));

    const kinds = KINDS.map((k) => {
        if (ids.has(k.id)) errors.push(`kind "${k.id}" is listed twice`);
        ids.add(k.id);
        if (!categories.has(k.category))
            errors.push(`kind "${k.id}": unknown category "${k.category}"`);
        if (!["gate", "records", "manual"].includes(k.ci))
            errors.push(`kind "${k.id}": ci must be gate, records or manual`);
        if (k.ci !== "gate" && !k.why)
            errors.push(`kind "${k.id}" doesn't gate CI: say why in \`why\``);
        for (const glob of k.files) {
            const m = matcher([glob]);
            if (!files.some(m))
                errors.push(
                    `kind "${k.id}": \`${glob}\` matches no tracked file (moved or gone?)`,
                );
        }
        const inc = matcher(k.files);
        const exc = matcher(k.exclude);
        return { ...k, claims: (p) => inc(p) && !exc(p) };
    });

    const isCandidate = matcher(CANDIDATES);
    const isExcluded = matcher(CANDIDATES_EXCLUDE);
    for (const path of files) {
        if (!isCandidate(path) || isExcluded(path)) continue;
        const owners = kinds.filter((k) => !k.fallback && k.claims(path));
        if (owners.length > 1) {
            errors.push(
                `${path} is claimed by ${owners.map((k) => `"${k.id}"`).join(" and ")}: narrow one with \`exclude\``,
            );
        } else if (
            owners.length === 0 &&
            !kinds.some((k) => k.fallback && k.claims(path))
        ) {
            errors.push(
                `${path} belongs to no kind: add it to a kind in scripts/test-inventory.mjs, or add a kind (check OVERLAPS first)`,
            );
        }
    }

    for (const o of OVERLAPS)
        for (const id of o.kinds)
            if (!ids.has(id))
                errors.push(`overlap "${o.name}": no kind "${id}"`);
    for (const p of PENDING)
        if (!categories.has(p.category))
            errors.push(`pending #${p.pr}: unknown category "${p.category}"`);

    return errors;
}

const cell = (s) => String(s).replace(/\|/g, "\\|").replace(/\n/g, " ");
const code = (s) => `\`${s}\``;
const short = (glob) => glob.replace(/^packages\//, "");
const pr = (n) => `[#${n}](${REPO}/pull/${n})`;
const ciText = (k) => (k.ci === "gate" ? "gate" : `${k.ci}: ${k.why}`);

export function render() {
    const byId = Object.fromEntries(KINDS.map((k) => [k.id, k]));
    const out = [];
    out.push(
        "<!-- Generated from scripts/test-inventory.mjs by scripts/check-test-inventory.mjs --write. Edit that file, not this one. -->",
        "",
        "# Test inventory",
        "",
        "Every kind of test, benchmark and check in the repository, grouped by what it guards. A kind is a family of tests with one purpose and one way of running; adding cases to an existing kind changes nothing here.",
        "",
        "How to run tests (rebuilds, Cypress, the non-interactive commands) is in [TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md](../TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md).",
        "",
        "**This page is generated, and CI keeps it true.** The list lives in [`scripts/test-inventory.mjs`](../scripts/test-inventory.mjs). `node scripts/check-test-inventory.mjs` fails CI when a file that looks like a test, benchmark or check belongs to no kind, when a kind's files are gone, or when this page is out of date. So a new kind of test can't land without a line in that file, where a reviewer can ask whether we already have it. Before adding a kind, read [Overlaps](#overlaps).",
        "",
        "**The CI column:**",
        "",
        "- **gate:** a failure fails CI.",
        "- **records:** runs in CI and records numbers, but doesn't fail on them.",
        "- **manual:** run by hand. Each says why it isn't in CI: most are too long, too noisy on shared runners, or need something CI doesn't have.",
        "",
        "**The cores:** the JS core is `packages/doenetml-worker-javascript`, the one that ships today. The cells core is `packages/cells-core`, the Rust/wasm core meant to replace it. The Rust core is `packages/doenetml-worker-rust`, an earlier Rust core.",
        "",
        "Paths below leave out the leading `packages/`.",
        "",
    );

    for (const c of CATEGORIES) {
        const kinds = KINDS.filter((k) => k.category === c.id);
        out.push(`## ${c.name}`, "");
        if (c.about) out.push(c.about, "");
        out.push("| Kind | What it checks | Where | CI | Run |");
        out.push("| --- | --- | --- | --- | --- |");
        for (const k of kinds) {
            const where = k.files.map((g) => code(short(g))).join("<br>");
            out.push(
                `| ${cell(k.name)} | ${cell(k.checks)} | ${cell(where)} | ${cell(ciText(k))} | ${cell(code(k.run))} |`,
            );
        }
        out.push("");
    }

    out.push(
        "## In open PRs",
        "",
        "New kinds proposed but not yet merged. When one merges, its PR moves it into the kinds above (the check fails until it does, if it adds files).",
        "",
        "| PR | Kind | Section | What it adds |",
        "| --- | --- | --- | --- |",
    );
    for (const p of PENDING) {
        const cat = CATEGORIES.find((c) => c.id === p.category).name;
        out.push(
            `| ${pr(p.pr)} | ${cell(p.name)} | ${cat} | ${cell(p.adds)} |`,
        );
    }
    out.push("");

    out.push(
        "## Overlaps",
        "",
        "Kinds that measure close to the same thing. Before adding another, extend one of these. The linked issues propose merging them down.",
        "",
    );
    for (const o of OVERLAPS) {
        const names = o.kinds.map((id) => byId[id].name).join(", ");
        const pending = o.pending.length
            ? `; pending: ${o.pending.map(pr).join(", ")}`
            : "";
        const issue = o.issue
            ? ` ([#${o.issue}](${REPO}/issues/${o.issue}))`
            : "";
        out.push(`- **${o.name}**${issue}: ${names}${pending}.`);
        if (o.note) out.push(`  ${o.note}`);
    }
    out.push("");
    return out.join("\n");
}

const isMain = process.argv[1] === fileURLToPath(import.meta.url);
if (isMain) {
    const errors = check(trackedFiles());
    const page = render();
    if (process.argv.includes("--write")) {
        writeFileSync(join(ROOT, PAGE), page);
        console.log(`wrote ${PAGE}`);
    } else {
        let current = "";
        try {
            current = readFileSync(join(ROOT, PAGE), "utf8");
        } catch {}
        if (current !== page)
            errors.push(
                `${PAGE} is out of date: run node scripts/check-test-inventory.mjs --write`,
            );
    }
    if (errors.length) {
        console.error(
            `Test inventory: ${errors.length} problem(s)\n` +
                errors.map((e) => `  - ${e}`).join("\n"),
        );
        process.exit(1);
    }
    console.log(
        `Test inventory: ${KINDS.length} kinds, every test file accounted for.`,
    );
}
