/**
 * Guards the cells core's worker, `dist-cells/`, against silent growth: each
 * file in `cells-size-budgets.json` is held to its raw ceiling and to its
 * ceiling at brotli quality 11, what a host serves. Fails when a file is
 * over either, when a budgeted file is missing (the build did not run, or
 * a file was renamed and its budget would silently stop guarding), and
 * when `dist-cells/` holds a file no budget names, so somebody decides
 * whether it deserves one. Source maps are not served to a student and
whether it deserves one. Source maps are not served to a student and
 * are skipped.
 *
 * A wasm's budget also has `maxRepeatedDataBytes`, for its constant data
 * that repeats earlier data in runs of 256 bytes or more. It catches a
 * large Rust `const` table read from two crates, of which each holds its
 * own copy: `COMPONENT_DEFS` was once carried twice that way (331 kB). Such
 * a table is a `static`. *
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

/** The memory a wasm file's active data segments write, as one buffer from
 * the lowest address written. */
function dataImage(wasm) {
    let at = 8;
    const leb = () => {
        let value = 0;
        for (let shift = 0; ; shift += 7) {
            const byte = wasm[at++];
            value += (byte & 127) * 2 ** shift;
            if (byte < 128) return value;
        }
    };
    const segments = [];
    while (at < wasm.length) {
        const section = wasm[at++];
        const size = leb();
        const end = at + size;
        if (section === 11) {
            for (let n = leb(); n > 0; n--) {
                const kind = leb();
                if (kind === 2) leb(); // the memory's index
                let offset = -1;
                if (kind !== 1) {
                    at++; // i32.const
                    offset = leb();
                    at++; // end
                }
                const length = leb();
                if (offset >= 0)
                    segments.push([offset, wasm.subarray(at, at + length)]);
                at += length;
            }
        }
        at = end;
    }
    let [low, high] = [Infinity, 0];
    for (const [offset, bytes] of segments) {
        low = Math.min(low, offset);
        high = Math.max(high, offset + bytes.length);
    }
    const image = Buffer.alloc(Math.max(high - low, 0));
    for (const [offset, bytes] of segments) image.set(bytes, offset - low);
    return image;
}

/** How many bytes of `image` repeat earlier ones in runs of 256 or more.
 * Runs start at a multiple of 4, as tables do, and mostly zero ones don't
 * count: they cost a wasm file nothing. */
function repeatedBytes(image) {
    const SEED = 64;
    const firstAt = new Map();
    let total = 0;
    let at = 0;
    while (at + SEED <= image.length) {
        const seed = image.latin1Slice(at, at + SEED);
        const first = firstAt.get(seed);
        if (first === undefined) {
            firstAt.set(seed, at);
        } else {
            let zeros = 0;
            for (let i = 0; i < SEED; i++) if (image[at + i] === 0) zeros++;
            if (zeros < 56) {
                let n = SEED;
                while (
                    at + n < image.length &&
                    image[at + n] === image[first + n]
                )
                    n++;
                if (n >= 256) {
                    total += n;
                    at += n - (n % 4);
                    continue;
                }
            }
        }
        at += 4;
    }
    return total;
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
        if (budget.maxRepeatedDataBytes !== undefined) {
            const repeated = repeatedBytes(dataImage(buffer));
            const max = budget.maxRepeatedDataBytes;
            lines.push(
                `  ${relative} (repeated data): ${kb(repeated)} of ${kb(max)}`,
            );
            if (repeated > max)
                problems.push(
                    `${relative} holds ${kb(repeated)} of constant data that repeats other data in it, over ${kb(max)}. ` +
                        `Look for a large \`const\` table that two crates read, and make it a \`static\`.`,
                );
        }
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
