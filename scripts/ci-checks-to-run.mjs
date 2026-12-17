#!/usr/bin/env node
// Which of CI's path-filtered checks a change can affect (the `Checks` job of
// .github/workflows/ci.yml). Lists the changed files itself, with `git diff
// --name-only BASE HEAD` (BASE from the environment, `HEAD^1` by default: a
// pull request's checkout is its merge commit, whose first parent is the
// base), and writes `<check>=true|false` lines to $GITHUB_OUTPUT, or to
// stdout without it. CHANGED_FILES, a JSON array, replaces the diff (for
// trying it out).
//
// A check runs when a changed file is in a package its build reaches. That
// set is the package's wireit inputs, followed across packages from every
// script the package declares: its dependencies (`../utils:build`) and the
// files it reads from other packages (`../doenetml-iframe/src/...`). So it
// follows the build as packages change rather than a list kept by hand. It
// is meant to be conservative: when in doubt, a check runs.
//
// - Not a pull request (a push to main, a manual run): every check runs.
// - A file outside `packages/` runs every check, unless it is documentation
//   (`docs/`, a top-level Markdown file) or a changeset. The root
//   `package.json`, the lockfile, `scripts/`, `.github/` and the Rust
//   toolchain all reach every build.
// - Any error (no git, a base it can't diff against, a package.json it can't
//   read): every check runs, and the step still succeeds.
//
// Usage: node scripts/ci-checks-to-run.mjs            (in a PR's checkout)
//        CHANGED_FILES='["packages/lsp/src/x.ts"]' EVENT_NAME=pull_request node scripts/ci-checks-to-run.mjs
//        node scripts/ci-checks-to-run.mjs --self-test

import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/**
 * Each check, and the packages (directory names under `packages/`) whose
 * builds it reads. `extra` lists packages that count beyond the build
 * closure.
 */
export const CHECKS = {
    // The standalone bundle's size (`npm run check:size -w packages/standalone`).
    size_standalone: { from: ["standalone"] },
    // The cells worker's size (`dist-cells/`, built by doenetml-worker).
    size_cells_worker: { from: ["doenetml-worker"] },
    // The language server bundle (`npm run check:size -w packages/lsp`).
    size_lsp: { from: ["lsp"] },
    // The cells core's long-session memory (`wasm-memory.mjs --session`):
    // the cells core's wasm, and the worker that ships it.
    wasm_session: { from: ["cells-core"], extra: ["doenetml-worker"] },
};

/** The wireit dependencies of every script of each package, by directory. */
function readGraph() {
    const graph = new Map();
    for (const dir of readdirSync(join(root, "packages"))) {
        const file = join(root, "packages", dir, "package.json");
        if (!existsSync(file)) continue;
        const pkg = JSON.parse(readFileSync(file, "utf8"));
        const deps = new Set();
        for (const script of Object.values(pkg.wireit ?? {})) {
            for (const dep of script.dependencies ?? []) {
                const spec = typeof dep === "string" ? dep : dep.script;
                // `../other:script` is another package; `:script` is this one.
                const m = /^\.\.\/([^:/]+):/.exec(spec ?? "");
                if (m) deps.add(m[1]);
            }
            // A file of another package the script reads directly
            // (`../doenetml-iframe/src/shared-core-pool.ts`, imported by the
            // standalone coordinator) makes that package an input too.
            // `../../scripts/...` is outside packages/, which runs every
            // check anyway.
            for (const file of script.files ?? []) {
                const m = /^!?\.\.\/([^/.][^/]*)\//.exec(file);
                if (m) deps.add(m[1]);
            }
        }
        graph.set(dir, deps);
    }
    return graph;
}

/** The packages reachable from `from` through wireit dependencies. */
export function closure(graph, from) {
    const seen = new Set();
    const stack = [...from];
    while (stack.length) {
        const dir = stack.pop();
        if (seen.has(dir)) continue;
        seen.add(dir);
        for (const dep of graph.get(dir) ?? []) stack.push(dep);
    }
    return seen;
}

/** Whether a file outside `packages/` leaves every build as it was. */
function inertOutsidePackages(file) {
    return (
        file.startsWith("docs/") ||
        file.startsWith(".changeset/") ||
        (!file.includes("/") && file.toLowerCase().endsWith(".md"))
    );
}

/** `{check: boolean}` for the changed files, or every check for null. */
export function checksToRun(files, graph = readGraph()) {
    const all = Object.fromEntries(Object.keys(CHECKS).map((k) => [k, true]));
    if (!Array.isArray(files)) return all;
    const out = {};
    for (const [check, { from, extra = [] }] of Object.entries(CHECKS)) {
        const reach = closure(graph, from);
        for (const dir of extra) reach.add(dir);
        out[check] = files.some((file) => {
            const m = /^packages\/([^/]+)\//.exec(file);
            if (m) return reach.has(m[1]);
            return !inertOutsidePackages(file);
        });
    }
    return out;
}

/** The changed files of this pull request, or null (every check runs). */
function changedFiles() {
    if (process.env.EVENT_NAME !== "pull_request") return null;
    try {
        if (process.env.CHANGED_FILES) {
            const files = JSON.parse(process.env.CHANGED_FILES);
            return Array.isArray(files) ? files : null;
        }
        const base = process.env.BASE || "HEAD^1";
        const out = execFileSync(
            "git",
            ["diff", "--name-only", "--no-renames", base, "HEAD"],
            { cwd: root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
        );
        return out.split("\n").filter(Boolean);
    } catch (e) {
        console.error(`ci-checks-to-run: every check runs (${e.message})`);
        return null;
    }
}

function selfTest() {
    const graph = readGraph();
    const expect = (files, want) => {
        const got = checksToRun(files, graph);
        for (const [k, v] of Object.entries(want)) {
            if (got[k] !== v) {
                throw new Error(
                    `${JSON.stringify(files)}: ${k} is ${got[k]}, expected ${v}`,
                );
            }
        }
    };
    const every = Object.fromEntries(Object.keys(CHECKS).map((k) => [k, true]));
    expect(null, every);
    expect(["package-lock.json"], every);
    expect([".github/workflows/ci.yml"], every);
    expect(["scripts/typecheck.mjs"], every);
    expect(["docs/principles/values.md", "README.md", ".changeset/x.md"], {
        size_standalone: false,
        size_cells_worker: false,
        size_lsp: false,
        wasm_session: false,
    });
    expect(["packages/cells-core/crates/cells-core/src/lib.rs"], {
        size_standalone: true,
        size_cells_worker: true,
        size_lsp: true,
        wasm_session: true,
    });
    expect(["packages/lsp/src/server.ts"], {
        size_lsp: true,
        wasm_session: false,
    });
    expect(["packages/doenetml-worker/src/index.ts"], {
        size_cells_worker: true,
        wasm_session: true,
    });
    // The standalone coordinator reads a file of doenetml-iframe (a wireit
    // `files` entry, not a dependency).
    expect(["packages/doenetml-iframe/src/shared-core-pool.ts"], {
        size_standalone: true,
    });
    expect(["packages/docs-nextra/pages/index.mdx"], {
        size_cells_worker: false,
        size_lsp: false,
        wasm_session: false,
    });
    console.log("ci-checks-to-run: self-test passed");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    if (process.argv.includes("--self-test")) {
        selfTest();
    } else {
        let run;
        try {
            run = checksToRun(changedFiles());
        } catch (e) {
            console.error(`ci-checks-to-run: every check runs (${e.message})`);
            run = checksToRun(null, new Map());
        }
        const lines = Object.entries(run)
            .map(([k, v]) => `${k}=${v}`)
            .join("\n");
        if (process.env.GITHUB_OUTPUT) {
            appendFileSync(process.env.GITHUB_OUTPUT, lines + "\n");
        }
        console.log(lines);
    }
}
