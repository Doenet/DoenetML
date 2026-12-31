/**
 * Check the files of each published package's build: that the cells core is
 * where hosts and other releases look for it, and that nothing of the
 * JavaScript core is there.
 *
 * `scripts/published-build-guard.ts` keeps the JavaScript core out of a
 * package's code. This is for what a build copies into place, which no import
 * reaches: the core's worker, its WASM, the package's `package.json`.
 *
 * Run it with `npm run check:published-files`, after the packages are built.
 */
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const PACKAGES = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../packages",
);

const CELLS_WORKER = "doenetml-worker/index.js";
const CELLS_WASM = "cells_wasm_bg.wasm";
const JS_CORE_WASM = "lib_doenetml_worker_bg.wasm";

/** The cells core's worker is about 0.2 MB; the JavaScript core's, which had
 * the same name, 8.7 MB. */
const WORKER_LIMIT = 1_000_000;

/** What each published package holds of the core, by the directory that is
 * published. `docs/cells-cutover-plan.md` has the table. */
export const PUBLISHED = [
    {
        dir: "doenetml/dist",
        core: [CELLS_WORKER, `doenetml-worker/${CELLS_WASM}`],
    },
    {
        dir: "standalone/dist",
        core: [CELLS_WORKER, `doenetml-worker/${CELLS_WASM}`],
    },
    // It loads `@doenet/standalone`, at its own version, from the CDN.
    { dir: "doenetml-iframe/dist/component", core: [] },
    // No worker: the core runs in the process, from the WASM on disk.
    { dir: "doenetml-headless/dist", core: [CELLS_WASM] },
    // The language server's. The preview's is inlined in its script.
    {
        dir: "vscode-extension/extension",
        core: [`build/doenetml-worker/${CELLS_WASM}`],
    },
];

/** The `@doenet` packages that a published one may depend on, because npm has
 * them. */
const ON_NPM = [
    "@doenet/doenetml",
    "@doenet/standalone",
    "@doenet/doenetml-iframe",
    "@doenet/doenetml-headless",
    "@doenet/prefigure",
];

/**
 * What is wrong with a package's published files.
 *
 * @param {{ path: string, size: number }[]} files
 * @param {string[]} core the files of the core it should have.
 * @param {Record<string, any>} manifest its `package.json`.
 * @returns {string[]}
 */
export function publishedFileProblems(files, core, manifest) {
    const problems = [];
    const isCore = (file) =>
        /(^|\/)doenetml-worker\/index\.js$/.test(file) ||
        [CELLS_WASM, JS_CORE_WASM].includes(path.posix.basename(file));
    const found = files.filter((file) => isCore(file.path));

    for (const file of core) {
        if (!found.some((f) => f.path === file)) {
            problems.push(`${file} is missing`);
        }
    }
    for (const file of found) {
        if (path.posix.basename(file.path) === JS_CORE_WASM) {
            problems.push(`${file.path} is the JavaScript core's`);
        } else if (!core.includes(file.path)) {
            problems.push(`${file.path} should not be there`);
        } else if (file.path.endsWith(".js") && file.size > WORKER_LIMIT) {
            problems.push(
                `${file.path} is ${file.size} bytes, over ${WORKER_LIMIT}: is it the JavaScript core's?`,
            );
        }
    }
    for (const field of [
        "dependencies",
        "peerDependencies",
        "optionalDependencies",
    ]) {
        for (const name of Object.keys(manifest[field] ?? {})) {
            if (name.startsWith("@doenet/") && !ON_NPM.includes(name)) {
                problems.push(`its ${field} name ${name}, which is private`);
            }
        }
    }
    return problems;
}

/** The files npm would publish from `dir`, or, for the extension, which is not
 * an npm package, every file in it. */
function publishedFiles(dir) {
    if (dir.endsWith(path.join("vscode-extension", "extension"))) {
        return fs
            .readdirSync(dir, { recursive: true, withFileTypes: true })
            .filter((entry) => entry.isFile())
            .map((entry) => {
                const file = path.join(entry.parentPath, entry.name);
                return {
                    path: path.relative(dir, file).split(path.sep).join("/"),
                    size: fs.statSync(file).size,
                };
            });
    }
    const listing = JSON.parse(
        execFileSync(
            "npm",
            ["pack", "--dry-run", "--json", "--ignore-scripts"],
            { cwd: dir, encoding: "utf8", maxBuffer: 1 << 28 },
        ),
    );
    // npm 12 gives an object by package name, earlier ones an array.
    return Object.values(listing)[0].files;
}

function main() {
    let failed = false;
    for (const { dir, core } of PUBLISHED) {
        const absolute = path.join(PACKAGES, dir);
        const manifestFile = path.join(absolute, "package.json");
        if (!fs.existsSync(manifestFile)) {
            console.error(`packages/${dir}: not built`);
            failed = true;
            continue;
        }
        const files = publishedFiles(absolute);
        const problems = publishedFileProblems(
            files,
            core,
            JSON.parse(fs.readFileSync(manifestFile, "utf8")),
        );
        if (problems.length === 0) {
            console.log(`packages/${dir}: OK (${files.length} files)`);
            continue;
        }
        failed = true;
        console.error(`packages/${dir}:`);
        for (const problem of problems) console.error(`  ${problem}`);
    }
    if (failed) process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
