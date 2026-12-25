// Write every docs example and every spec case's document as inputs of the
// fuzz targets: `node scripts/fuzz-corpus.mjs <dir> [target...]` writes
// <dir>/<target>/<hash>, for load_json, load_binary and load_and_tick
// unless some are named, and `--source` the DoenetML too, in <dir>/source.
// Not committed: the fuzzer's job makes them, so they are what the docs and
// the specs say that night. Needs the parser built
// (`npm run build -w @doenet/parser`).
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { parse as parseYaml } from "yaml";
import { encodeDast } from "./cdast-encode.mjs";

const repo = path.resolve(import.meta.dirname, "../../..");
const args = process.argv.slice(2);
const withSource = args.includes("--source");
const [dir, ...named] = args.filter((a) => a !== "--source");
if (!dir) throw Error("usage: fuzz-corpus.mjs <dir> [target...] [--source]");
const targets = named.length
    ? named
    : ["load_json", "load_binary", "load_and_tick"];

/** The fenced blocks of `text`: the info string and the lines of each. */
function* fences(text) {
    let open;
    for (const line of text.split(/\r?\n/)) {
        const m = line.match(/^(\s*)(`{3,}|~{3,})\s*(.*)$/);
        if (!open) {
            if (m)
                open = {
                    indent: m[1].length,
                    fence: m[2],
                    info: m[3],
                    body: [],
                };
        } else if (m && !m[3] && m[2].startsWith(open.fence)) {
            yield [open.info, open.body.join("\n")];
            open = undefined;
        } else {
            const leading = line.match(/^\s*/)[0].length;
            open.body.push(line.slice(Math.min(leading, open.indent)));
        }
    }
}

/** The files under `at` whose name ends in `ext`. */
const files = (at, ext) =>
    readdirSync(at, { recursive: true })
        .filter((f) => f.endsWith(ext))
        .sort()
        .map((f) => path.join(at, f));

const sources = new Set();
for (const file of files(
    path.join(repo, "packages/docs-nextra/content"),
    ".mdx",
))
    for (const [info, body] of fences(readFileSync(file, "utf8")))
        if (/^doenet-(example|editor|editor-horiz|viewer)\b/.test(info))
            sources.add(body);
const docs = sources.size;
for (const specs of ["docs/principles", "docs/tags"])
    for (const file of files(path.join(repo, specs), ".md"))
        for (const [info, body] of fences(readFileSync(file, "utf8")))
            if (info === "yaml case") {
                const { doenetML } = parseYaml(body);
                if (typeof doenetML === "string") sources.add(doenetML);
            }
if (docs === 0 || sources.size === docs)
    throw Error("found no docs example, or no spec case: has a fence changed?");

/** `o` without its source positions, as `parse-dast.mjs` strips them. */
function strip(o, attributes = false) {
    if (Array.isArray(o)) return o.map((x) => strip(x));
    if (!o || typeof o !== "object") return o;
    return Object.fromEntries(
        Object.entries(o)
            .filter(
                ([k]) => attributes || (k !== "position" && k !== "sources"),
            )
            .map(([k, v]) => [k, strip(v, !attributes && k === "attributes")]),
    );
}

// What a student does (`testing::fuzz::acts`), as in fuzz-seeds.sh.
const acts = Buffer.from(
    "000000080100300200050000050100060200060300070000100000",
    "hex",
);
for (const target of withSource ? [...targets, "source"] : targets)
    mkdirSync(path.join(dir, target), { recursive: true });
for (const source of sources) {
    const dast = normalizeDocumentDast(lezerToDast(source));
    const json = Buffer.from(JSON.stringify(strip(dast)));
    const length = Buffer.alloc(4);
    length.writeUInt32LE(json.length);
    const inputs = {
        load_json: () => json,
        load_binary: () => encodeDast(dast),
        // JSON, which the targets change as a tree (`testing::mutate`).
        load_and_tick: () => Buffer.concat([length, json, acts]),
        source: () => source,
    };
    const name = createHash("sha1").update(source).digest("hex");
    for (const target of withSource ? [...targets, "source"] : targets)
        writeFileSync(path.join(dir, target, name), inputs[target]());
}
console.log(`${docs} docs examples, ${sources.size - docs} spec documents`);
