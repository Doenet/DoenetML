import { afterEach, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { readCellsWasm, CELLS_WASM_ENV } from "../src/cellsWasm";
import {
    CORE_ENV,
    javascriptCoreFactory,
    loadDefaultCoreFactory,
} from "../src/defaultCore";

// The built package reading its own copy with no override is in
// `built-package.test.ts`; these are the override.
describe("readCellsWasm", () => {
    afterEach(() => {
        vi.unstubAllEnvs();
    });

    it("reads the file the environment variable names", async () => {
        const dir = fs.mkdtempSync(path.join(os.tmpdir(), "doenet-wasm-"));
        try {
            const file = path.join(dir, "cells.wasm");
            fs.writeFileSync(file, Uint8Array.from([0, 97, 115, 109]));
            vi.stubEnv(CELLS_WASM_ENV, file);
            expect([...(await readCellsWasm())]).toEqual([0, 97, 115, 109]);
        } finally {
            fs.rmSync(dir, { recursive: true, force: true });
        }
    });

    it("says where it looked, and why, when it cannot read it", async () => {
        const missing = path.join(os.tmpdir(), "no-such-dir", "cells.wasm");
        vi.stubEnv(CELLS_WASM_ENV, missing);
        await expect(readCellsWasm()).rejects.toThrow(
            `Could not read the DoenetML cells core WASM at ${missing} (from ${CELLS_WASM_ENV})`,
        );
    });
});

describe("the default core", () => {
    afterEach(() => {
        vi.unstubAllEnvs();
    });

    it("is the JavaScript core when DOENET_HEADLESS_CORE is javascript, and refuses any other name", async () => {
        vi.stubEnv(CORE_ENV, "javascript");
        expect(await loadDefaultCoreFactory()).toBe(javascriptCoreFactory);
        vi.stubEnv(CORE_ENV, "rust");
        await expect(loadDefaultCoreFactory()).rejects.toThrow(
            `${CORE_ENV} must be cells or javascript, not "rust".`,
        );
    });
});
