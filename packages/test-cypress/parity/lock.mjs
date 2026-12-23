#!/usr/bin/env node
/**
 * The parity harness's CI lock: runs the harness on the fixed documents of
 * `lock/documents/` and fails on any difference between the two viewers that
 * `lock/known.json` doesn't record; a recorded difference that is gone must
 * have its record removed. See `lock/README.md`.
 *
 * Until the streams settle, only a new difference fails; a recorded one that
 * is gone is a warning (a GitHub annotation in CI) listing what to retire,
 * and stream L re-records. `--strict` (or PARITY_LOCK_STRICT=1) fails on
 * those too.
 *
 *   node parity/lock.mjs [--record] [--strict] [--url URL] [--jobs J] [--out DIR]
 *   node parity/lock.mjs --check-only --out DIR   (compare a finished run)
 *   node parity/lock.mjs --add KEY[,KEY...] --from DIR  (copy documents of a
 *       harness run in DIR into the fixed set)
 */
import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { ownerOf } from "./owners.mjs";
import { collectCorpus, LOCK_DIR } from "./corpus.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const KNOWN = path.join(here, "lock/known.json");

function parseArgs(argv) {
    const o = {
        record: false,
        strict: process.env.PARITY_LOCK_STRICT === "1",
        checkOnly: false,
        out: path.join(here, "out-lock"),
        pass: [],
        add: null,
        from: null,
    };
    for (let i = 0; i < argv.length; i++) {
        const a = argv[i];
        if (a === "--record") o.record = true;
        else if (a === "--check-only") o.checkOnly = true;
        else if (a === "--strict") o.strict = true;
        else if (a === "--out") o.out = path.resolve(argv[++i]);
        else if (a === "--add") o.add = argv[++i].split(",");
        else if (a === "--from") o.from = path.resolve(argv[++i]);
        else if (a === "--url" || a === "--jobs") o.pass.push(a, argv[++i]);
        else if (a === "--no-cache") o.pass.push(a);
        else throw Error(`unknown argument ${a}`);
    }
    return o;
}

/**
 * What differs in one document, as stable signatures:
 *  - `failed:<viewer>`: the viewer didn't render;
 *  - `pixels`: more than the tolerance of pixels differ, frame aligned;
 *  - `dom:<component>`: an element of that renderer is missing, extra or
 *    different;
 *  - `style:<component>:<property>`: a computed style of an element the DOM
 *    diff matched differs.
 * Each has the component whose renderer owes the fix (`pixels` the
 * document's).
 */
export function signatures(r) {
    const out = new Map();
    if (r.failed) {
        for (const v of ["js", "prototype"]) {
            if (r.failed[v]) out.set(`failed:${v}`, "document");
        }
        return out;
    }
    if (r.visibleAligned) out.set("pixels", "document");
    for (const d of r.dom) out.set(`dom:${d.comp}`, d.comp);
    for (const s of r.styles) out.set(`style:${s.comp}:${s.prop}`, s.comp);
    return out;
}

/** What a new difference looks like in this run, for a CI log whose diff
 * images can't be fetched: the pixel shares and sizes, the elements behind
 * a DOM or style difference, and the viewers' errors. */
function detail(r, sig) {
    const out = [];
    if (r.failed) out.push(`failed: ${JSON.stringify(r.failed)}`);
    if (sig === "pixels" && r.pixel) {
        const comps = Object.entries(r.pixel.comps)
            .map(([c, v]) => `${c} ${(100 * v).toFixed(0)}%`)
            .join(", ");
        out.push(
            `pixels differ: ${(100 * r.pixel.ratio).toFixed(3)}% (${(100 * r.pixel.aligned).toFixed(3)}% aligned), ` +
                `sizes js ${r.pixel.size[0].join("x")} prototype ${r.pixel.size[1].join("x")}, by ${comps || "?"}`,
        );
    }
    const [kind, comp, prop] = sig.split(":");
    if (kind === "dom") {
        for (const d of r.dom.filter((d) => d.comp === comp).slice(0, 4)) {
            out.push(`${d.side}: ${d.line.slice(0, 120)}`);
        }
    }
    if (kind === "style") {
        for (const st of r.styles
            .filter((st) => st.comp === comp && st.prop === prop)
            .slice(0, 2)) {
            out.push(`${st.sig}: ${st.old} -> ${st.new}`);
        }
    }
    for (const v of ["js", "prototype"]) {
        for (const e of (r.errors?.[v] ?? []).slice(0, 2)) {
            out.push(`${v} error: ${e.slice(0, 160)}`);
        }
    }
    return out.map((l) => `\n      ${l}`).join("");
}

function loadKnown() {
    return fs.existsSync(KNOWN)
        ? JSON.parse(fs.readFileSync(KNOWN, "utf8"))
        : { documents: {} };
}

function check(results, known, record) {
    const problems = [];
    const retired = [];
    const next = { ...known, documents: {} };
    const seen = new Set();
    let identical = 0;
    for (const r of results) {
        seen.add(r.key);
        const sigs = signatures(r);
        if (!sigs.size) identical++;
        const rec = known.documents[r.key];
        const recorded = new Map(
            (rec?.known ?? []).map((k) => [k.diff, k.issue]),
        );
        // a record's note (what gap it waits on) is kept when re-recording
        const notes = new Map(
            (rec?.known ?? [])
                .filter((k) => k.note)
                .map((k) => [k.diff, k.note]),
        );
        const entry = { origin: r.origin, known: [] };
        for (const [sig, comp] of [...sigs].sort()) {
            // a spec-correct difference has no issue (null): the spec it follows is
            // in its note
            const issue = recorded.has(sig)
                ? recorded.get(sig)
                : ownerOf(comp).issue;
            const note = notes.get(sig);
            entry.known.push(
                note ? { diff: sig, issue, note } : { diff: sig, issue },
            );
            if (!recorded.has(sig)) {
                problems.push(
                    `new difference in ${r.origin} (${r.key}): ${sig} — fix it, or record it with its issue` +
                        detail(r, sig),
                );
            }
        }
        for (const [sig, issue] of recorded) {
            if (!sigs.has(sig)) {
                retired.push(
                    `fixed in ${r.origin} (${r.key}): ${sig} (${issue == null ? "spec-correct" : `#${issue}`}${notes.has(sig) ? `, ${notes.get(sig)}` : ""}) — remove its record from lock/known.json`,
                );
            }
        }
        next.documents[r.key] = entry;
    }
    for (const key of Object.keys(known.documents)) {
        if (!seen.has(key)) {
            problems.push(
                `${key} is recorded in lock/known.json but not in lock/documents/`,
            );
        }
    }
    if (record) {
        fs.writeFileSync(KNOWN, JSON.stringify(next, null, 4) + "\n");
    }
    return { problems, retired, identical };
}

function add(keys, from) {
    const results = JSON.parse(
        fs.readFileSync(path.join(from, "results.json"), "utf8"),
    );
    const corpus = new Map(
        collectCorpus({ sources: ["docs", "spec", "cypress"] }).map((d) => [
            d.key,
            d,
        ]),
    );
    fs.mkdirSync(LOCK_DIR, { recursive: true });
    for (const key of keys) {
        const doc = corpus.get(key);
        const r = results.find((x) => x.key === key);
        if (!doc || !r) throw Error(`${key} is not in ${from}'s run`);
        if (doc.private) throw Error(`${key} is private`);
        const name = key.replace(/^[a-z]+-/, "") + ".doenet";
        fs.writeFileSync(
            path.join(LOCK_DIR, name),
            `<!-- from ${doc.origin} -->\n${doc.doenetML}`,
        );
    }
}

function main() {
    const o = parseArgs(process.argv.slice(2));
    if (o.add) {
        add(o.add, o.from ?? path.join(here, "out"));
        return;
    }
    if (!o.checkOnly) {
        const r = spawnSync(
            process.execPath,
            [
                path.join(here, "run.mjs"),
                "--sources",
                "lock",
                "--sample",
                "0",
                "--out",
                o.out,
                ...o.pass,
            ],
            { stdio: "inherit" },
        );
        if (r.status !== 0) process.exit(r.status ?? 1);
    }
    const results = JSON.parse(
        fs.readFileSync(path.join(o.out, "results.json"), "utf8"),
    );
    const { problems, retired, identical } = check(
        results,
        loadKnown(),
        o.record,
    );
    console.log(
        `\nParity lock: ${results.length} documents, ${identical} identical; ` +
            `${problems.length} new differences, ${retired.length} recorded differences gone.`,
    );
    if (o.record) {
        console.log(`Recorded ${KNOWN}.`);
        return;
    }
    for (const p of problems) console.log(`  ✗ ${p}`);
    if (problems.length) {
        const rep = path.join(o.out, "report.json");
        const blocked = fs.existsSync(rep)
            ? (JSON.parse(fs.readFileSync(rep, "utf8")).meta?.blocked ?? [])
            : [];
        if (blocked.length) {
            console.log(`  off-origin requests refused: ${blocked.join(", ")}`);
        }
    }
    for (const p of retired) console.log(`  ${o.strict ? "✗" : "!"} ${p}`);
    if (retired.length && process.env.GITHUB_ACTIONS) {
        // one annotation, so the run's summary lists what can be retired
        const list = retired.slice(0, 40).join("%0A");
        console.log(
            `::warning title=Parity lock: ${retired.length} recorded differences are gone::` +
                `Fixed, so their records in packages/test-cypress/parity/lock/known.json can be retired (stream L re-records every 3 hours):%0A${list}`,
        );
    }
    const failing = o.strict
        ? problems.length + retired.length
        : problems.length;
    if (failing) {
        console.log(
            "\nA new difference is a regression: fix it, or, if it is accepted, record it " +
                "(`npm run parity:lock -w @doenet/test-cypress -- --record` rewrites lock/known.json " +
                "from this run; keep only the entries you mean, each with its issue). " +
                `The run's report is in ${o.out}/report.md, its diff images in ${o.out}/diffs/.`,
        );
        process.exit(1);
    }
}

main();
