#!/usr/bin/env node
/**
 * Run the tests of `crates/cells-core` as `cargo test` does, sooner: the
 * files of `tests/` are built as one binary, not linked one by one (linking the
 * 800 takes most of the time).
 *
 *     node scripts/test-all.mjs [filter...]
 *
 * With no filter it runs the crate's unit tests too. A filter is part of a
 * test's path, its file's name first: `diagnostics::`, `line::slope`.
 *
 * The one binary's sources are written to `tests/zz_all/`, which git
 * ignores, and removed at the end: each file of `tests/` copied as a module.
 */
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const crate = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../crates/cells-core",
);
const tests = path.join(crate, "tests");
const all = path.join(tests, "zz_all");
/** Modules the files share, each declared once at the binary's root. */
const SHARED = { common: "common/mod.rs", sessions: "common/sessions.rs" };

function writeSources() {
    fs.rmSync(all, { recursive: true, force: true });
    fs.mkdirSync(all);
    const main = [
        "//! Written by scripts/test-all.mjs.",
        "#![allow(warnings)]",
    ];
    for (const [name, file] of Object.entries(SHARED)) {
        main.push("#[macro_use]", `#[path = "../${file}"]`, `mod ${name};`);
    }
    const files = fs.readdirSync(tests).filter((f) => f.endsWith(".rs"));
    for (const file of files.sort()) {
        const source = fs
            .readFileSync(path.join(tests, file), "utf8")
            // The shared module, in place of a copy of its own.
            .replace(
                /^(?:#\[path[^\n]*\]\n)?(#\[macro_use\]\n)?(?:pub )?mod (common|sessions);/gm,
                "use crate::$2;",
            )
            // Paths are from the file, now one folder further down.
            .replace(/(include(?:_str|_bytes)?!\(\s*")(?=\w)/g, "$1../");
        fs.writeFileSync(path.join(all, file), source);
        main.push(`mod ${path.basename(file, ".rs")};`);
    }
    fs.writeFileSync(path.join(all, "main.rs"), main.join("\n") + "\n");
    return files.length;
}

const filters = process.argv.slice(2);
// An interrupt stops cargo, and the sources are still removed.
process.on("SIGINT", () => {});
let status = 1;
try {
    console.log(`${writeSources()} test files, as one binary`);
    const args = ["test", "-p", "cells-core", "--no-fail-fast"];
    if (filters.length === 0) {
        args.push("--lib");
    }
    args.push("--test", "zz_all", "--", ...filters);
    status =
        spawnSync("cargo", args, { cwd: crate, stdio: "inherit" }).status ?? 1;
} finally {
    fs.rmSync(all, { recursive: true, force: true });
}
process.exit(status);
