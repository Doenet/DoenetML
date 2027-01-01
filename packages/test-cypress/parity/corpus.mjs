/**
 * The documents the parity harness renders, gathered from the repository's
 * own sources plus any directories of `.doenet` files passed in.
 *
 * Each document is `{ key, source, origin, doenetML }`:
 *  - `key` is stable across runs and edits elsewhere in a file: the source
 *    kind and a short hash of the DoenetML (two identical documents are one);
 *  - `origin` says where it came from (`docs/...mdx:LINE`, `tags/x.md:LINE`,
 *    `cypress/...cy.js:LINE`, or `dir:<basename>` for an external directory).
 *    For an external directory, only the file's basename is kept, so a
 *    report never names a private file's location or content beyond that.
 */
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { parse as parseYaml } from "yaml";

const here = path.dirname(fileURLToPath(import.meta.url));
export const REPO = path.resolve(here, "../../..");

const DOCS_DIR = path.join(REPO, "packages/docs-nextra/content");
const SPEC_DIRS = [
    ["principles", path.join(REPO, "docs/principles")],
    ["tags", path.join(REPO, "docs/tags")],
];
/** The end-to-end specs of the new viewer and of 0.7's. */
const CYPRESS_DIRS = [
    path.join(REPO, "packages/test-cypress/cypress/e2e"),
    path.join(REPO, "packages/doenetml-legacy/test/cypress/e2e"),
];
/** The CI lock's fixed documents (`lock/README.md`). */
export const LOCK_DIR = path.join(here, "lock/documents");

/** The docs' code-block languages that the site renders through a core
 * (as `docsExamples.ts` in the JavaScript worker's tests reads them). */
const DOCS_LANGS = new Set([
    "doenet-example",
    "doenet-editor",
    "doenet-editor-horiz",
    "doenet-viewer",
]);

export function hash(text) {
    return createHash("sha256").update(text).digest("hex").slice(0, 10);
}

function walk(dir, test, out = []) {
    if (!fs.existsSync(dir)) return out;
    for (const entry of fs
        .readdirSync(dir, { withFileTypes: true })
        .sort((a, b) => (a.name < b.name ? -1 : 1))) {
        const p = path.join(dir, entry.name);
        if (entry.isDirectory()) {
            if (entry.name !== "node_modules") walk(p, test, out);
        } else if (test(entry.name)) out.push(p);
    }
    return out;
}

/** Fenced blocks of a markdown file: `{ line, lang, meta, body }`. */
function fences(content) {
    const blocks = [];
    const lines = content.split(/\r?\n/);
    let open;
    for (const [i, text] of lines.entries()) {
        if (!open) {
            const m = text.match(/^(\s*)(`{3,}|~{3,})\s*([^\s`]*)(.*)$/);
            if (m) {
                open = {
                    fence: m[2],
                    indent: m[1].length,
                    line: i + 1,
                    lang: m[3],
                    meta: m[4].trim(),
                    body: [],
                };
            }
            continue;
        }
        const close = text.match(/^\s*(`{3,}|~{3,})\s*$/);
        if (
            close &&
            close[1][0] === open.fence[0] &&
            close[1].length >= open.fence.length
        ) {
            blocks.push({ ...open, body: open.body.join("\n") });
            open = undefined;
            continue;
        }
        let t = text;
        for (let k = 0; k < open.indent && t[0] === " "; k++) t = t.slice(1);
        open.body.push(t);
    }
    return blocks;
}

function docsExamples() {
    const docs = [];
    for (const file of walk(DOCS_DIR, (n) => n.endsWith(".mdx"))) {
        const rel = path.relative(DOCS_DIR, file);
        for (const b of fences(fs.readFileSync(file, "utf8"))) {
            if (!DOCS_LANGS.has(b.lang)) continue;
            docs.push({
                source: "docs",
                origin: `docs/${rel}:${b.line}`,
                doenetML: b.body,
            });
        }
    }
    return docs;
}

function specCases() {
    const docs = [];
    for (const [label, dir] of SPEC_DIRS) {
        for (const file of walk(dir, (n) => n.endsWith(".md"))) {
            const rel = path.relative(dir, file);
            for (const b of fences(fs.readFileSync(file, "utf8"))) {
                if (b.lang !== "yaml" || b.meta !== "case") continue;
                let c;
                try {
                    c = parseYaml(b.body);
                } catch {
                    continue;
                }
                if (typeof c?.doenetML !== "string") continue;
                docs.push({
                    source: "spec",
                    origin: `${label}/${rel}:${b.line}`,
                    doenetML: c.doenetML,
                });
            }
        }
    }
    return docs;
}

/**
 * The DoenetML of the Cypress specs: each template literal given as a
 * `doenetML` value (`doenetML: \`...\``, `const doenetML = \`...\``) that has
 * no `${...}` in it. A spec's own steps (typing, clicking) are not replayed:
 * the harness compares the initial render.
 */
function cypressDocs() {
    const docs = [];
    const re = /doenetML\s*(?::|=)\s*`((?:[^`\\]|\\.)*)`/g;
    const files = CYPRESS_DIRS.flatMap((dir) =>
        walk(dir, (n) => n.endsWith(".cy.js")).map((file) => ({
            file,
            rel: path.relative(dir, file),
        })),
    );
    for (const { file, rel } of files) {
        const content = fs.readFileSync(file, "utf8");
        for (const m of content.matchAll(re)) {
            const raw = m[1];
            if (raw.includes("${")) continue;
            const doenetML = raw.replace(/\\(.)/g, "$1");
            if (!doenetML.trim()) continue;
            const line = content.slice(0, m.index).split("\n").length;
            docs.push({
                source: "cypress",
                origin: `cypress/${rel}:${line}`,
                doenetML,
            });
        }
    }
    return docs;
}

/** The CI lock's documents: copies, so an edit elsewhere doesn't change
 * the set. The origin is where each was copied from (its first line). */
function lockDocs() {
    if (!fs.existsSync(LOCK_DIR)) return [];
    return fs
        .readdirSync(LOCK_DIR)
        .filter((n) => n.endsWith(".doenet"))
        .sort()
        .map((n) => {
            const text = fs.readFileSync(path.join(LOCK_DIR, n), "utf8");
            const m = /^<!-- from (.+?) -->\n/.exec(text);
            return {
                source: "lock",
                origin: m ? m[1] : `lock:${n}`,
                doenetML: m ? text.slice(m[0].length) : text,
                lockFile: n,
            };
        });
}

function dirDocs(dir) {
    return walk(path.resolve(dir), (n) => n.endsWith(".doenet")).map((f) => ({
        source: "dir",
        origin: `dir:${path.basename(f)}`,
        doenetML: fs.readFileSync(f, "utf8"),
        private: true,
    }));
}

/**
 * The corpus: `sources` picks among `docs`, `spec`, `cypress` (and `lock`,
 * the CI lock's fixed set); `dirs` adds
 * directories of `.doenet` files. Documents are deduplicated by their
 * DoenetML (the first origin is kept).
 */
export function collectCorpus({
    sources = ["docs", "spec", "cypress"],
    dirs = [],
} = {}) {
    const all = [];
    if (sources.includes("docs")) all.push(...docsExamples());
    if (sources.includes("spec")) all.push(...specCases());
    if (sources.includes("cypress")) all.push(...cypressDocs());
    if (sources.includes("lock")) all.push(...lockDocs());
    for (const d of dirs) all.push(...dirDocs(d));
    const seen = new Map();
    for (const doc of all) {
        const h = hash(doc.doenetML.trim());
        if (seen.has(h)) continue;
        seen.set(h, { key: `${doc.source}-${h}`, ...doc });
    }
    return [...seen.values()];
}

/** A deterministic sample of `n` documents per source (all when `n` is 0). */
export function sampleCorpus(docs, n, seed = 1) {
    if (!n) return docs;
    const bySource = new Map();
    for (const d of docs) {
        if (!bySource.has(d.source)) bySource.set(d.source, []);
        bySource.get(d.source).push(d);
    }
    const out = [];
    for (const [source, list] of bySource) {
        // A private directory is always run whole: it is the priority set;
        // so is the CI lock's fixed set.
        if (source === "dir" || source === "lock") {
            out.push(...list);
            continue;
        }
        const ranked = [...list].sort((a, b) =>
            hash(`${seed}:${a.key}`) < hash(`${seed}:${b.key}`) ? -1 : 1,
        );
        out.push(...ranked.slice(0, n));
    }
    return out;
}
