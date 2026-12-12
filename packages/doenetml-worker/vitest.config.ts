import { defineConfig } from "vitest/config";

// Tests for the worker: the cells bridge and the cells core's headless
// core, and an integration test of the FlatDast converters (`flatDastFromJS`,
// `flatDastUpdateFromJS`, which live in `doenetml-worker-javascript/src/flatDast`
// with their unit tests). The `*.coreIntegration` spec stands up a real
// JavaScript core (loading the rust resolver WASM from disk, as
// `doenetml-worker-javascript`'s own tests do) to verify the converter against
// authentic core output. The default node environment supports both; the
// tests read the WASM via `fs`, so no Comlink/Web Worker machinery is needed.
export default defineConfig({
    test: {
        include: ["src/**/*.test.ts"],
        testTimeout: 180000,
    },
});
