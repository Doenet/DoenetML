/**
 * The instrumented build of the cells wasm, in `.bench/wasm-use/build/`, from
 * the link of the last release build (`npm run build -w @doenet/cells-core`),
 * which it leaves as it is:
 *
 * - `named.wasm`: that link through the same wasm-bindgen and wasm-opt as the
 *   shipped one, with the names of its functions. Its code must be the
 *   shipped code, byte for byte, which this checks: so a function's size here
 *   is its size in the file a page loads.
 * - `instrumented.wasm`: `named.wasm` with binaryen's `wasm-split
 *   --instrument`, which notes each function's first call.
 *
 * `BINARYEN` names the folder with `wasm-opt` and `wasm-split`, else they are
 * taken from the PATH. Use the version the shipped build used (117).
 */
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { codeOf } from "./wasm.mjs";

const packages = path.resolve(import.meta.dirname, "../..");
export const buildDir = path.join(packages, "benchmark/.bench/wasm-use/build");
const cells = path.join(packages, "cells-core");

function tool(name) {
    return process.env.BINARYEN ? path.join(process.env.BINARYEN, name) : name;
}

function run(cmd, args) {
    execFileSync(cmd, args, { stdio: ["ignore", "ignore", "inherit"] });
}

/** The wasm-bindgen of the version the lockfile pins, where wasm-pack keeps
 * it, else the PATH's. */
function wasmBindgen() {
    const lock = fs.readFileSync(path.join(cells, "Cargo.lock"), "utf8");
    const version = lock.match(
        /name = "wasm-bindgen"\nversion = "([^"]+)"/,
    )?.[1];
    const cache = path.join(
        process.env.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache"),
        ".wasm-pack",
    );
    for (const dir of fs.existsSync(cache) ? fs.readdirSync(cache) : []) {
        if (!dir.startsWith("wasm-bindgen") || !dir.endsWith(version)) continue;
        for (const bin of ["wasm-bindgen", "bin/wasm-bindgen"]) {
            const at = path.join(cache, dir, bin);
            if (fs.existsSync(at)) return at;
        }
    }
    return "wasm-bindgen";
}

/** wasm-opt's options for the shipped build (`crates/cells-wasm`). */
function shippedOptions() {
    const toml = fs.readFileSync(
        path.join(cells, "crates/cells-wasm/Cargo.toml"),
        "utf8",
    );
    const list = toml.match(/^wasm-opt = \[([^\]]*)\]/m)?.[1];
    if (!list) throw Error("no wasm-opt options in crates/cells-wasm");
    return [...list.matchAll(/"([^"]+)"/g)].map((m) => m[1]);
}

fs.mkdirSync(buildDir, { recursive: true });
const target = process.env.CARGO_TARGET_DIR ?? path.join(cells, "target");
const at = (name) => path.join(buildDir, name);
run(wasmBindgen(), [
    path.join(target, "wasm32-unknown-unknown/wasm-release/cells_wasm.wasm"),
    "--target",
    "web",
    "--no-typescript",
    "--out-dir",
    buildDir,
    "--out-name",
    "cells_wasm", // it names the imports too, as the glue has them
]);
run(tool("wasm-opt"), [
    at("cells_wasm_bg.wasm"),
    ...shippedOptions(),
    "-g",
    "-o",
    at("named.wasm"),
]);
const shipped = codeOf(
    fs.readFileSync(path.join(cells, "pkg/cells_wasm_bg.wasm")),
);
if (!codeOf(fs.readFileSync(at("named.wasm"))).equals(shipped)) {
    throw Error(
        "the named build's code isn't the shipped build's: was pkg/ built from this target folder, by this wasm-opt?",
    );
}
run(tool("wasm-split"), [
    "--instrument",
    at("named.wasm"),
    "-g",
    "-o",
    at("instrumented.wasm"),
]);
console.log(
    `the named build's code is the shipped build's (${shipped.length} bytes); instrumented: ${at("instrumented.wasm")}`,
);
