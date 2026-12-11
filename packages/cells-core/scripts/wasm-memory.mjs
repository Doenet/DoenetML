// The wasm linear memory a load needs: for each fixture, in a fresh
// process, how much the memory grew while `new Core(bytes)` ran. Linear
// memory never shrinks, so this is the load's high-water mark as a page
// keeps it, which a native counting allocator only approximates.
//
// Usage: node scripts/wasm-memory.mjs [--pkg <dir>] <fixture>...
// `--pkg` defaults to this package's `pkg/` (`npm run build`); a fixture is
// a name in `fixtures/` (its `.cdast`, else its `.json`) or a file path.
//
// `--session [--check]` drives one long session in one wasm instance
// instead (Doenet/DoenetML#3022), as a page keeps one for as long as it is
// open: 10,000 drags of a point under a symbolic `<math>`, each to a new
// place; 100 loads of `fixtures/sir.doenet`, each core freed before the
// next, as the editor's Refresh does; then 5,000 keystrokes into a
// `<textInput>` echoed by a `<text>`, each prefix interned and requested
// as the bridge does. Linear memory never shrinks, so a drive's growth
// shows only above the peak of the ones before it: they run from the
// smallest peak to the largest. After each it prints the linear memory and the runtime
// string table's bytes as JSON. With `--check` it fails when one is over
// its ceiling in `scripts/wasm-memory-session.json`. Session memory only
// grows today, so the ceilings sit just above today's numbers: a change
// that grows it fails, and one that reclaims it (#3023) lowers them.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);

/** The documents of the session drive. */
const SYMBOLIC = `<graph><point name="p">(1, 2)</point></graph>
<math name="m" simplify>$p.x x^2 + 1</math>`;
const TYPED = `<textInput name="ti" />
<text name="t">$ti</text>`;
const DRAGS = 10_000;
const KEYS = 5_000;
const RELOADS = 100;

/** The wire-format DAST of a DoenetML source, as the bridge sends it. */
async function dastOf(source) {
    const { lezerToDast, normalizeDocumentDast } =
        await import("@doenet/parser");
    const { encodeDast } = await import("./cdast-encode.mjs");
    return encodeDast(normalizeDocumentDast(lezerToDast(source)));
}

/** The drive of `--session`, in this process's one instance. */
async function session(pkg) {
    const mod = await import(pathToFileURL(resolve(pkg, "cells_wasm.js")));
    const wasm = await mod.default({
        module_or_path: readFileSync(resolve(pkg, "cells_wasm_bg.wasm")),
    });
    const memory = () => wasm.memory.buffer.byteLength;
    const out = { start: memory() };
    function cellOf(core, path) {
        const [comp, prop] = path.split(".");
        return core.prop_cells(core.resolve_path(comp), prop)[0];
    }

    let core = new mod.Core(await dastOf(SYMBOLIC));
    const x = cellOf(core, "p.x");
    out.symbolic_loaded = memory();
    for (let k = 0; k < DRAGS; k++) core.request([x], [2 + k / 8]);
    out.symbolic_drags = memory();
    core.free();

    const sir = await dastOf(
        readFileSync(resolve(here, "../fixtures/sir.doenet"), "utf8"),
    );
    core = new mod.Core(sir);
    core.free();
    out.reload_first = memory();
    for (let k = 1; k < RELOADS; k++) new mod.Core(sir).free();
    out.reloads = memory();

    core = new mod.Core(await dastOf(TYPED));
    const value = cellOf(core, "ti.value");
    const loadedStrings = core.string_bytes_len();
    let typed = "";
    for (let k = 0; k < KEYS; k++) {
        typed += String.fromCharCode(97 + (k % 26));
        core.request([value], [core.intern(typed)]);
    }
    out.keystroke_string_bytes = core.string_bytes_len() - loadedStrings;
    out.keystrokes = memory();
    core.free();

    return out;
}

if (args[0] === "--session") {
    let pkg = resolve(here, "../pkg");
    const p = args.indexOf("--pkg");
    if (p >= 0) pkg = resolve(args[p + 1]);
    const out = await session(pkg);
    const mib = (b) => `${(b / 2 ** 20).toFixed(2)} MiB`;
    console.log(
        [
            `linear memory at start             ${mib(out.start)}`,
            `  symbolic document loaded         ${mib(out.symbolic_loaded)}`,
            `  after ${DRAGS} symbolic drags      ${mib(out.symbolic_drags)}`,
            `  after one load of sir            ${mib(out.reload_first)}`,
            `  after ${RELOADS} loads of sir           ${mib(out.reloads)}`,
            `  after ${KEYS} keystrokes            ${mib(out.keystrokes)}  (runtime strings +${mib(out.keystroke_string_bytes)})`,
        ].join("\n"),
    );
    console.log(JSON.stringify(out));
    if (args.includes("--check")) {
        const { ceilings } = JSON.parse(
            readFileSync(resolve(here, "wasm-memory-session.json"), "utf8"),
        );
        const over = Object.entries(ceilings).filter(
            ([k, max]) => !(out[k] <= max),
        );
        // A load that leaks: the 100th leaves more than the first.
        const leak = out.reloads - out.reload_first;
        if (leak > 2 ** 20)
            over.push([`reloads - reload_first (${leak})`, 2 ** 20]);
        for (const [k, max] of over)
            console.error(
                `✗ ${k}: ${out[k] ?? ""} bytes, over its ceiling ${max}`,
            );
        if (over.length) process.exit(1);
        console.log("Every measure is within its ceiling.");
    }
} else if (args[0] === "--child") {
    const [, pkg, file] = args;
    const mod = await import(pathToFileURL(resolve(pkg, "cells_wasm.js")));
    const wasm = await mod.default({
        module_or_path: readFileSync(resolve(pkg, "cells_wasm_bg.wasm")),
    });
    const before = wasm.memory.buffer.byteLength;
    new mod.Core(new Uint8Array(readFileSync(file)));
    console.log(wasm.memory.buffer.byteLength - before);
} else {
    let pkg = resolve(here, "../pkg");
    if (args[0] === "--pkg") {
        pkg = resolve(args[1]);
        args.splice(0, 2);
    }
    for (const name of args) {
        const file =
            [".cdast", ".json"]
                .map((ext) => resolve(here, "../fixtures", name + ext))
                .find(existsSync) ?? resolve(name);
        const grew = execFileSync(process.execPath, [
            fileURLToPath(import.meta.url),
            "--child",
            pkg,
            file,
        ]);
        const mb = (Number(grew) / 2 ** 20).toFixed(2);
        console.log(`${name.padEnd(20)} ${mb.padStart(8)} MiB`);
    }
}
