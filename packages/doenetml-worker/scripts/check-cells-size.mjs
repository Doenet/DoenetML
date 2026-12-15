/**
 * Guards the cells core's worker, `dist-cells/`, against silent growth: each
 * file in `cells-size-budgets.json` is held to its raw ceiling and to its
 * ceiling at brotli quality 11, what a host serves. Fails when a file is
 * over either, when a budgeted file is missing (the build did not run, or
 * a file was renamed and its budget would silently stop guarding), and
 * when `dist-cells/` holds a file no budget names, so somebody decides
 * whether it deserves one. Source maps are not served to a student and
 * are skipped.
 *
 *   npm run check:size -w packages/doenetml-worker
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const PACKAGE_ROOT = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "..",
);
const BUDGETS_FILE = path.join(PACKAGE_ROOT, "cells-size-budgets.json");
const DIST = "dist-cells";

function kb(bytes) {
    return `${(bytes / 1000).toFixed(1)} kB`;
}

function brotli(buffer) {
    return zlib.brotliCompressSync(buffer, {
        params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
    }).length;
}

function main() {
    const { files } = JSON.parse(fs.readFileSync(BUDGETS_FILE, "utf-8"));
    const problems = [];
    const lines = [];
    for (const [relative, budget] of Object.entries(files)) {
        for (const key of ["maxBytes", "maxBrotliBytes"]) {
            if (!Number.isFinite(budget[key]) || budget[key] <= 0)
                problems.push(
                    `${relative}: "${key}" must be a positive number`,
                );
        }
        const file = path.join(PACKAGE_ROOT, relative);
        if (!fs.existsSync(file)) {
            problems.push(
                `${relative} is missing: build the package first (npm run build -w packages/doenetml-worker), or move its budget if it was renamed`,
            );
            continue;
        }
        const buffer = fs.readFileSync(file);
        const sizes = [
            ["raw", buffer.length, budget.maxBytes],
            ["brotli", brotli(buffer), budget.maxBrotliBytes],
        ];
        for (const [what, size, max] of sizes) {
            lines.push(
                `  ${relative} (${what}): ${kb(size)} of ${kb(max)} (${((size / max) * 100).toFixed(1)}%)`,
            );
            if (size > max)
                problems.push(
                    `${relative} (${what}) is ${kb(size)}, over its ${kb(max)} ceiling by ${kb(size - max)}. ` +
                        `If the growth is intended, raise the ceiling and the observation in ` +
                        `packages/doenetml-worker/cells-size-budgets.json in the same commit.`,
                );
        }
    }
    const dist = path.join(PACKAGE_ROOT, DIST);
    if (fs.existsSync(dist)) {
        for (const name of fs.readdirSync(dist)) {
            const relative = `${DIST}/${name}`;
            if (name.endsWith(".map") || relative in files) continue;
            problems.push(
                `${relative} has no budget in cells-size-budgets.json: add one, or keep it out of ${DIST}/`,
            );
        }
    }
    console.log(`Cells worker sizes:\n${lines.join("\n")}`);
    if (problems.length) {
        console.error(`\n${problems.map((p) => `✗ ${p}`).join("\n")}`);
        process.exit(1);
    }
    console.log("\nEvery file in dist-cells/ is within its budget.");
}

main();
