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
// `<textInput>` echoed by a `<text>`, each prefix a typed text (ADR 0121)
// requested as the bridge does. Linear memory never shrinks, so a drive's growth
// shows only above the peak of the ones before it: they run from the
// smallest peak to the largest. It prints linear memory after each drive
// and the text the keystrokes leave: the strings they interned and the
// typed text the input holds. With `--check` it fails when a page
// count moves, up or down, by more than PAGE_SLACK from what
// `scripts/wasm-memory-session.json` records, when the runtime strings'
// bytes differ at all, or when the 100th load of sir holds more than the
// 10th; `SPEC_UPDATE=1` records the measures, so a change shows in its
// diff. There are no ceilings.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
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
/** The load of sir the last is compared with: one the heap has settled by
 * (see `--check`). */
const SETTLED = 10;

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
    for (let k = 1; k < SETTLED; k++) new mod.Core(sir).free();
    out.reload_settled = memory();
    for (let k = SETTLED; k < RELOADS; k++) new mod.Core(sir).free();
    out.reloads = memory();

    core = new mod.Core(await dastOf(TYPED));
    const value = cellOf(core, "ti.value");
    const loadedStrings = core.string_bytes_len();
    let typed = "";
    for (let k = 0; k < KEYS; k++) {
        typed += String.fromCharCode(97 + (k % 26));
        core.request([value], [core.typed_text(typed)]);
    }
    out.keystroke_string_bytes =
        core.string_bytes_len() - loadedStrings + core.typed_bytes();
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
            `  after ${SETTLED} loads of sir            ${mib(out.reload_settled)}`,
            `  after ${RELOADS} loads of sir           ${mib(out.reloads)}`,
            `  after ${KEYS} keystrokes            ${mib(out.keystrokes)}  (text kept +${mib(out.keystroke_string_bytes)})`,
        ].join("\n"),
    );
    console.log(JSON.stringify(out));
    // Linear memory in 64 KiB pages. The toolchain is pinned
    // (rust-toolchain.toml), so the same source gives the same pages, but
    // any change to the core moves a page count by one now and then
    // (allocator placement, not growth): held exactly, every such change
    // merged beside another fails main. A page count may move by
    // PAGE_SLACK; growth past it, or any change in the strings' bytes,
    // fails. SPEC_UPDATE=1 records them.
    const PAGE = 65536;
    const recorded = {
        pages_at_start: out.start / PAGE,
        pages_symbolic_loaded: out.symbolic_loaded / PAGE,
        pages_after_drags: out.symbolic_drags / PAGE,
        pages_after_one_load_of_sir: out.reload_first / PAGE,
        pages_after_keystrokes: out.keystrokes / PAGE,
        keystroke_string_bytes: out.keystroke_string_bytes,
    };
    const file = resolve(here, "wasm-memory-session.json");
    if (process.env.SPEC_UPDATE) {
        const kept = JSON.parse(readFileSync(file, "utf8"));
        kept.recorded = recorded;
        writeFileSync(file, JSON.stringify(kept, null, 4) + "\n");
        console.log(`recorded in ${file}`);
    }
    if (args.includes("--check")) {
        const failures = [];
        // An invariant, not a record: a load whose core is freed leaves
        // nothing behind, so the 100th load of sir holds exactly the
        // memory of the 10th. Not of the first: the first few loads after
        // the drags can grow memory once, by a few pages, as the allocator
        // settles around what the drags left, and then never again (on one
        // build, 90 pages at the first load, 93 by the sixth, 93 at the
        // 3,000th; 91 throughout with no drags before). A leak grows
        // memory at every load, so the 10th and the 100th still catch it,
        // with no slack.
        if (out.reloads !== out.reload_settled)
            failures.push(
                `the ${RELOADS}th load of sir holds ${out.reloads - out.reload_settled} bytes more than the ${SETTLED}th: a load leaks`,
            );
        const want = JSON.parse(readFileSync(file, "utf8")).recorded;
        // At most 2% of the recorded pages, and at least 2 pages.
        const PAGE_SLACK = (pages) => Math.max(2, Math.ceil(pages * 0.02));
        for (const [k, v] of Object.entries(recorded)) {
            const slack = k.startsWith("pages_") ? PAGE_SLACK(want[k]) : 0;
            if (!(Math.abs(v - want[k]) <= slack))
                failures.push(
                    `${k}: ${want[k]} recorded, ${v} now` +
                        (slack ? ` (more than ${slack} apart)` : ""),
                );
        }
        for (const f of failures) console.error(`✗ ${f}`);
        if (failures.length) {
            console.error(
                "The session's memory changed. If the change is intended, rerun with SPEC_UPDATE=1 and commit scripts/wasm-memory-session.json with it.",
            );
            process.exit(1);
        }
        console.log(
            "Every measure is as recorded (pages within their slack), and the reloads leave nothing.",
        );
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
