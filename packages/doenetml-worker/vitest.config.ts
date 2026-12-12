import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

// Tests for the FlatDast converters (`flatDastFromJS`, `flatDastUpdateFromJS`).
// Most specs exercise plain TypeScript helpers, but the `*.coreIntegration`
// spec stands up a real JavaScript core (loading the rust resolver WASM from
// disk, as `doenetml-worker-javascript`'s own tests do) to verify the
// converter against authentic core output. The default node environment
// supports both; the integration test reads the WASM via `fs`, so no
// Comlink/Web Worker machinery is needed.
export default defineConfig({
    resolve: {
        // The cells core's test build (`pkg-test/`, ADR 0114): the shipped
        // binding with `Core.panic_for_test`, for the tests of the worker's
        // recovery from a trap. Its glue serves the shipped wasm as well,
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
        include: ["src/**/*.test.ts"],
        testTimeout: 180000,
    },
});
