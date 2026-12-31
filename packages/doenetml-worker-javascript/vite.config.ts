/// <reference types="vitest/config" />
import dts from "vite-plugin-dts";
import { defineConfig } from "vite";
import { suppressLogPlugin } from "../../scripts/vite-plugins";
import { principleTagDefinitions } from "./src/test/principles/registry";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [suppressLogPlugin(), dts({ rollupTypes: true })],
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                index: "./src/index.ts",
                // The `HeadlessCore` implementation for
                // `@doenet/doenetml-headless`, kept out of the main entry so
                // none of it reaches the browser worker bundle.
                headless: "./src/headless/index.ts",
            },
            formats: ["es"],
        },
        rollupOptions: {
            // `math-expressions` is also pulled in by `doenetml-worker`; we don't need two copies.
            // `lib-doenetml-worker` (the Rust resolver's wasm-bindgen glue) is
            // imported only by the headless entry; the package that ships it
            // bundles the glue beside the WASM it loads, so it is left to that
            // build rather than compiled into this one.
            external: ["math-expressions", "lib-doenetml-worker"],
        },
    },
    test: {
        testTimeout: 180000,
        pool: "threads",
        // Fail a test whose document reports an error after load (DIAGNOSTICS-1.1).
        setupFiles: ["./src/test/setupErrorsAfterLoad.ts"],
        // A cells marker out of date is reported, not failed, and summarized
        // at the end of the run (src/test/principles/markerDrift.ts).
        globalSetup: ["./src/test/principles/markerDriftSetup.ts"],
        // Every principle id (read from the headings of `docs/principles/`)
        // and tag statement id (`docs/tags/`),
        // `tier1` to `tier3`, `internal`, `rendering`, `math` and `changed`,
        // from `src/test/principles/registry.ts`. Tags are strict, so a test
        // tagged with anything else fails. Tag a test with
        // `{ tags: principle("VALUES-1.2") }`; run them with `--tags-filter tier1`.
        tags: principleTagDefinitions(),
    },
});
