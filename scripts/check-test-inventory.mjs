#!/usr/bin/env node
// Checks docs/TEST_INVENTORY.md against the tracked files. The page is edited
// by hand; this script reads its tables. CI runs it in the "Lint Typescript
// Code" job.
//
//   node scripts/check-test-inventory.mjs
//
// It fails when:
// - a file that looks like a test, benchmark or check (the page's "What
//   counts as a test file" list) belongs to no kind;
// - two kinds claim the same file, other than a fallback;
// - a kind's glob matches no tracked file: it moved or is gone;
// - a kind that doesn't gate CI doesn't say why;
// - two kinds share a name, or an overlap names a kind that isn't listed;
// - the page can't be read: a table row or list item it doesn't understand.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
export const PAGE = "docs/TEST_INVENTORY.md";

const KIND_HEADER = "| Kind | What it checks | Where | CI | Run |";
const CANDIDATES_HEADING = "What counts as a test file";
const OVERLAPS_HEADING = "Overlaps";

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

/** The cells of a table row, split on unescaped `|`. */
function cells(line) {
    const parts = [];
    let cur = "";
    for (let i = 0; i < line.length; i++) {
        if (line[i] === "\\" && line[i + 1] === "|") {
            cur += "|";
            i++;
        } else if (line[i] === "|") {
            parts.push(cur.trim());
            cur = "";
        } else cur += line[i];
    }
    parts.push(cur.trim());
    return parts.slice(1, -1);
}

const GLOB_ITEM = /^(fallback |not )?`([^`]+)`$/;

/** Reads the page: its kinds, its overlaps and its candidate globs. */
export function parse(text) {
    const errors = [];
    const kinds = [];
    const overlaps = [];
    const candidates = [];
    const candidatesExclude = [];
    let section = null;
    let inKindTable = false;

    text.split("\n").forEach((line, i) => {
        const at = `${PAGE}:${i + 1}`;
        const heading = /^## (.+)$/.exec(line);
        if (heading) {
            section = heading[1].trim();
            inKindTable = false;
            return;
        }
        if (line === KIND_HEADER) {
            inKindTable = true;
            return;
        }
        if (inKindTable) {
            if (!line.startsWith("|")) {
                inKindTable = false;
                return;
            }
            if (/^\|\s*-/.test(line)) return;
            const c = cells(line);
            if (c.length !== 5) {
                errors.push(
                    `${at}: a kind row needs 5 cells, found ${c.length}`,
                );
                return;
            }
            const [name, checks, where, ci, run] = c;
            const kind = {
                name,
                section,
                at,
                files: [],
                exclude: [],
                fallback: false,
            };
            let fallbacks = 0;
            for (const item of where.split("<br>").map((s) => s.trim())) {
                const m = GLOB_ITEM.exec(item);
                if (!m) {
                    errors.push(
                        `${at}: "${name}": can't read \`${item}\` in Where (a glob in backticks, optionally after \`not\` or \`fallback\`)`,
                    );
                    continue;
                }
                if (m[1] === "not ") kind.exclude.push(m[2]);
                else {
                    if (m[1] === "fallback ") fallbacks++;
                    kind.files.push(m[2]);
                }
            }
            // A kind is a catch-all or it isn't: every glob says so, or none.
            if (fallbacks && fallbacks !== kind.files.length)
                errors.push(
                    `${at}: "${name}": mark every glob \`fallback\`, or none`,
                );
            kind.fallback = fallbacks > 0;
            const ciMatch = /^(gate|records|manual)(?::\s*(.*))?$/.exec(ci);
            if (!ciMatch)
                errors.push(
                    `${at}: "${name}": CI must be \`gate\`, or \`records: why\` or \`manual: why\``,
                );
            else {
                kind.ci = ciMatch[1];
                kind.why = ciMatch[2];
            }
            if (!checks)
                errors.push(`${at}: "${name}": What it checks is empty`);
            if (!run) errors.push(`${at}: "${name}": Run is empty`);
            if (!kind.files.length)
                errors.push(`${at}: "${name}": Where names no files`);
            kinds.push(kind);
            return;
        }
        if (section === CANDIDATES_HEADING && line.startsWith("- ")) {
            const m = /^- (not )?`([^`]+)`$/.exec(line);
            if (!m) errors.push(`${at}: can't read this test-file glob`);
            else (m[1] ? candidatesExclude : candidates).push(m[2]);
            return;
        }
        if (section === OVERLAPS_HEADING && line.startsWith("- ")) {
            const m = /^- \*\*(.+?)\*\*(?: \(\[#\d+\]\([^)]*\)\))?: (.*)$/.exec(
                line,
            );
            if (!m) {
                errors.push(`${at}: can't read this overlap`);
                return;
            }
            const names = [...m[2].matchAll(/_([^_]+)_/g)].map((x) => x[1]);
            overlaps.push({ name: m[1], kinds: names, at });
        }
    });

    if (!candidates.length)
        errors.push(`${PAGE}: no "## ${CANDIDATES_HEADING}" globs found`);
    if (!kinds.length) errors.push(`${PAGE}: no kind tables found`);
    return { kinds, overlaps, candidates, candidatesExclude, errors };
}

export function check(text, files) {
    const page = parse(text);
    const errors = [...page.errors];
    const names = new Set();

    const kinds = page.kinds.map((k) => {
        if (names.has(k.name))
            errors.push(`${k.at}: two kinds are named "${k.name}"`);
        names.add(k.name);
        if (k.ci && k.ci !== "gate" && !k.why)
            errors.push(
                `${k.at}: "${k.name}" doesn't gate CI: say why after \`${k.ci}:\``,
            );
        for (const glob of k.files)
            if (!files.some(matcher([glob])))
                errors.push(
                    `${k.at}: "${k.name}": \`${glob}\` matches no tracked file (moved or gone?)`,
                );
        const inc = matcher(k.files);
        const exc = matcher(k.exclude);
        return { ...k, claims: (p) => inc(p) && !exc(p) };
    });

    const isCandidate = matcher(page.candidates);
    const isExcluded = matcher(page.candidatesExclude);
    for (const path of files) {
        if (!isCandidate(path) || isExcluded(path)) continue;
        const owners = kinds.filter((k) => !k.fallback && k.claims(path));
        if (owners.length > 1) {
            errors.push(
                `${path} is claimed by ${owners.map((k) => `"${k.name}"`).join(" and ")}: narrow one with \`not\``,
            );
        } else if (
            owners.length === 0 &&
            !kinds.some((k) => k.fallback && k.claims(path))
        ) {
            errors.push(
                `${path} belongs to no kind: add it to a kind's Where in ${PAGE}, or add a kind (read Overlaps first)`,
            );
        }
    }

    for (const o of page.overlaps) {
        if (o.kinds.length < 2)
            errors.push(
                `${o.at}: overlap "${o.name}" names fewer than two kinds`,
            );
        for (const n of o.kinds)
            if (!names.has(n))
                errors.push(`${o.at}: overlap "${o.name}": no kind "${n}"`);
    }

    return { errors, kinds };
}

function trackedFiles() {
    return execFileSync("git", ["ls-files", "-z"], {
        cwd: ROOT,
        encoding: "utf8",
        maxBuffer: 1 << 28,
    })
        .split("\0")
        .filter(Boolean);
}

const isMain = process.argv[1] === fileURLToPath(import.meta.url);
if (isMain) {
    const { errors, kinds } = check(
        readFileSync(join(ROOT, PAGE), "utf8"),
        trackedFiles(),
    );
    if (errors.length) {
        console.error(
            `Test inventory: ${errors.length} problem(s)\n` +
                errors.map((e) => `  - ${e}`).join("\n"),
        );
        process.exit(1);
    }
    console.log(
        `Test inventory: ${kinds.length} kinds, every test file accounted for.`,
    );
}
