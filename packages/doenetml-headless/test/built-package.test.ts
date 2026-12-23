import { describe, expect, it } from "vitest";
import { execFile } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { promisify } from "node:util";

// The published package's own `dist/`, imported from a plain Node process with
// no bundler, no vitest and no hint where either WASM is (the cells core's,
// the default, and the JavaScript core's resolver): each must be found beside
// the code, and the process must exit by itself afterwards
// (nothing left running, such as a save-throttle timer).
const DIST = path.resolve(import.meta.dirname, "../dist");

describe("the built package", () => {
    it("ships the WASM as files, not inlined, its own types, and a manifest without the private flag", () => {
        for (const wasm of [
            "cells_wasm_bg.wasm",
            "lib_doenetml_worker_bg.wasm",
        ]) {
            expect(
                fs.statSync(path.join(DIST, wasm)).size,
                wasm,
            ).toBeGreaterThan(1_000_000);
        }
        for (const file of fs.readdirSync(DIST)) {
            if (file.endsWith(".js")) {
                const code = fs.readFileSync(path.join(DIST, file), "utf8");
                expect(code, file).not.toContain("data:application/wasm");
            }
        }
        const manifest = JSON.parse(
            fs.readFileSync(path.join(DIST, "package.json"), "utf8"),
        );
        expect(manifest.private).toBeUndefined();
        expect(manifest.bin).toEqual({ "doenet-headless": "./cli.js" });
        expect(manifest.peerDependencies).toEqual({
            "math-expressions": "^3.0.0-alpha.1",
        });
        // The types a consumer uses are in the package itself, not imported
        // from `@doenet/utils`, which is not published with it.
        const types = fs.readFileSync(path.join(DIST, "index.d.ts"), "utf8");
        expect(types).toContain("export declare interface HeadlessCore");
        expect(types).not.toMatch(/utils\/dist|@doenet\/utils/);
    });

    it.each(["the cells core (the default)", "the JavaScript core"])(
        "loads the WASM and grades in plain Node, on %s",
        async (core) => {
            const options =
                core === "the JavaScript core"
                    ? "{ coreFactory: javascriptCoreFactory }"
                    : "{}";
            const script = `
            const { createHeadlessCore, gradeState, javascriptCoreFactory, setValue, submit } = await import(${JSON.stringify(path.join(DIST, "index.js"))});
            const options = ${options};
            const doenetML = '<answer name="a">x</answer>';
            const core = await createHeadlessCore({ doenetML, ...options });
            await setValue(core, { answer: "a", position: 1 }, "x");
            await submit(core, "a");
            const state = await core.serializeState();
            await core.terminate();
            const result = await gradeState(doenetML, 1, state, options);
            console.log(JSON.stringify(result.answers.map((a) => a.credit)));
        `;
            const env = { ...process.env };
            delete env.DOENET_HEADLESS_RESOLVER_WASM;
            delete env.DOENET_HEADLESS_CELLS_WASM;
            delete env.DOENET_HEADLESS_CORE;
            const { stdout } = await promisify(execFile)(
                process.execPath,
                ["--input-type=module", "-e", script],
                { env, timeout: 60000 },
            );
            expect(stdout.trim().split("\n").at(-1)).toBe("[1]");
        },
    );
});
