import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

// Tests for the worker: the cells bridge and the cells core's headless
// core, and an integration test of the FlatDast converters (`flatDastFromJS`,
// `flatDastUpdateFromJS`, which live in `doenetml-worker-javascript/src/flatDast`
// with their unit tests). The `*.coreIntegration` spec stands up a real
// JavaScript core (loading the rust resolver WASM from disk, as
// `doenetml-worker-javascript`'s own tests do) to verify the converter against
// authentic core output. The default node environment supports both; the
// tests read the WASM via `fs`, so no Comlink/Web Worker machinery is needed.
const testBuild = fileURLToPath(
    new URL("../cells-core/pkg-test/cells_wasm.js", import.meta.url),
);
if (!existsSync(testBuild)) {
    throw Error(
        "The cells core's test build is missing: run `npm run build:rust:test -w @doenet/cells-core` (the package's `npm test` runs it first).",
    );
}

export default defineConfig({
    resolve: {
        // The cells core's test build (`pkg-test/`, ADR 0114, proposed in
        // #3117): the shipped binding with `Core.panic_for_test`, for the
        // tests of the worker's recovery from a trap. Its glue serves the shipped wasm as well,
        // which lacks only that export.
        alias: {
            "@doenet/cells-core/pkg/cells_wasm.js": fileURLToPath(
                new URL(
                    "../cells-core/pkg-test/cells_wasm.js",
                    import.meta.url,
                ),
            ),
        },
    },
    test: {
        include: ["src/**/*.test.ts", "test/**/*.test.ts"],
        testTimeout: 180000,
    },
});
