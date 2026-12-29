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
// typed text the input holds. With `--check` it fails when linear memory
// ends above the page ceiling `scripts/wasm-memory-session.json` budgets,
// when the runtime strings' bytes differ at all from what it records
// (`SPEC_UPDATE=1` records them, so a change shows in its diff), or when
// the leak check finds a load that leaves anything behind.
//
// The leak check runs the same drives in the test build (`pkg-test/`, with
// the `alloc-count` feature's counted allocator; `--pkg-test <dir>`): each
// drive once to warm what a process keeps (the compile's bounded caches),
// then each again, and after every core is freed the heap's live bytes
// must be exactly what they were before it. A leak of one byte fails it,
// and a deliberate one (`leak_for_test`) checks that it does.
//
// Page counts are no longer compared between drives or loads: with nothing
// left behind, the allocator's placement still drifts under identical
// loads and grows memory once, late (#3865: zero bytes kept over sir's
// loads 2 to 60, measured natively with a counting allocator, while wasm
// memory grew by 3 pages at the 29th load and then stayed flat to the
// 400th). That is fragmentation, not a leak; the ceiling bounds it.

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
/** The leak check's drives, in the slower debug build: exact, so short. */
const LEAK_RELOADS = 20;
const LEAK_DRAGS = 1_000;
const LEAK_KEYS = 500;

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
        core.request([value], [core.typed_text(typed)]);
    }
    out.keystroke_string_bytes =
        core.string_bytes_len() - loadedStrings + core.typed_bytes();
    out.keystrokes = memory();
    core.free();

    return out;
}

/**
 * The leak check, in the test build's one instance: every drive once, to
 * warm what a process keeps, then each again, each core freed, with the
 * heap's live bytes after each exactly what they were before it. Its own
 * test last: a deliberate leak of 8 bytes must show. The failures found.
 */
async function leaks(pkg) {
    const mod = await import(pathToFileURL(resolve(pkg, "cells_wasm.js")));
    await mod.default({
        module_or_path: readFileSync(resolve(pkg, "cells_wasm_bg.wasm")),
    });
    if (typeof mod.live_heap_bytes !== "function") {
        return [
            `${pkg} has no live_heap_bytes: build it with \`npm run build:rust:test\``,
        ];
    }
    const live = () => mod.live_heap_bytes();
    const cellOf = (core, path) => {
        const [comp, prop] = path.split(".");
        return core.prop_cells(core.resolve_path(comp), prop)[0];
    };
    const [symbolic, sir, typedDoc] = [
        await dastOf(SYMBOLIC),
        await dastOf(
            readFileSync(resolve(here, "../fixtures/sir.doenet"), "utf8"),
        ),
        await dastOf(TYPED),
    ];
    const drives = {
        "a load of sir": () => new mod.Core(sir).free(),
        [`${LEAK_DRAGS} symbolic drags`]: () => {
            const core = new mod.Core(symbolic);
            const x = cellOf(core, "p.x");
            for (let k = 0; k < LEAK_DRAGS; k++) core.request([x], [2 + k / 8]);
            core.free();
        },
        [`${LEAK_KEYS} keystrokes`]: () => {
            const core = new mod.Core(typedDoc);
            const value = cellOf(core, "ti.value");
            let typed = "";
            for (let k = 0; k < LEAK_KEYS; k++) {
                typed += String.fromCharCode(97 + (k % 26));
                core.request([value], [core.typed_text(typed)]);
            }
            core.free();
        },
    };
    for (const drive of Object.values(drives)) drive();
    const failures = [];
    const runs = [
        ...Array(LEAK_RELOADS).fill("a load of sir"),
        `${LEAK_DRAGS} symbolic drags`,
        `${LEAK_KEYS} keystrokes`,
    ];
    for (const [k, name] of runs.entries()) {
        const before = live();
        drives[name]();
        const kept = live() - before;
        if (kept !== 0) {
            failures.push(
                `${name} (run ${k + 1}) leaves ${kept} bytes behind: a leak`,
            );
            break;
        }
    }
    const before = live();
    mod.leak_for_test(8);
    if (live() - before !== 8) {
        failures.push("the leak check missed a deliberate leak of 8 bytes");
    }
    return failures;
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
            `  after ${KEYS} keystrokes            ${mib(out.keystrokes)}  (text kept +${mib(out.keystroke_string_bytes)})`,
        ].join("\n"),
    );
    console.log(JSON.stringify(out));
    const PAGE = 65536;
    const recorded = { keystroke_string_bytes: out.keystroke_string_bytes };
    const file = resolve(here, "wasm-memory-session.json");
    if (process.env.SPEC_UPDATE) {
        const kept = JSON.parse(readFileSync(file, "utf8"));
        kept.recorded = recorded;
        writeFileSync(file, JSON.stringify(kept, null, 4) + "\n");
        console.log(`recorded in ${file}`);
    }
    if (args.includes("--check")) {
        const failures = [];
        const { budget, recorded: want } = JSON.parse(
            readFileSync(file, "utf8"),
        );
        // Linear memory never shrinks: where the session ends is its peak.
        const pages = out.keystrokes / PAGE;
        if (pages > budget.max_pages)
            failures.push(
                `linear memory ends at ${pages} pages, over the ceiling of ${budget.max_pages}`,
            );
        for (const [k, v] of Object.entries(recorded)) {
            if (v !== want[k])
                failures.push(`${k}: ${want[k]} recorded, ${v} now`);
        }
        const t = args.indexOf("--pkg-test");
        const pkgTest = resolve(
            t >= 0 ? args[t + 1] : resolve(here, "../pkg-test"),
        );
        failures.push(...(await leaks(pkgTest)));
        for (const f of failures) console.error(`✗ ${f}`);
        if (failures.length) {
            console.error(
                "The session's memory changed. A ceiling moves only by a decision; a change in the text's bytes, if intended, is recorded with SPEC_UPDATE=1 in scripts/wasm-memory-session.json.",
            );
            process.exit(1);
        }
        console.log(
            `Linear memory ends at ${pages} of ${budget.max_pages} pages, the text's bytes are as recorded, and no core leaves a byte behind.`,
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
