import { defineConfig } from "vite";

// Build `sharedCellsWasm.js` on its own: the page-side helper that compiles
// the cells core's wasm once for every cells worker (`compileCellsWasm`). A
// host page imports it as `@doenet/doenetml-worker/sharedCellsWasm.js`
// without the worker bundle (`index.js`), which it would otherwise ship to
// the page. It imports nothing; its types are the main build's
// `sharedCellsWasm.d.ts`, beside it.
export default defineConfig({
    build: {
        minify: false,
        sourcemap: true,
        // The other builds' output must stay: this runs after them.
        emptyOutDir: false,
        lib: {
            entry: "src/sharedCellsWasm.ts",
            fileName: () => "sharedCellsWasm.js",
            formats: ["es"],
        },
    },
});
