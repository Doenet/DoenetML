import { defineConfig } from "vite";
import dts from "vite-plugin-dts";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [dts({ rollupTypes: true })],
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                index: "./src/index.ts",
                // For a worker that renders catalogs it was sent: no locale
                // loaders and no bundled English (`src/worker.ts`).
                worker: "./src/worker.ts",
            },
            formats: ["es"],
        },
        // Note there is no `rollupOptions.external`: `@fluent/bundle` and
        // `@fluent/langneg` are deliberately bundled in, because this package
        // is inlined into the viewer, the worker, and the LSP, none of which
        // resolve bare specifiers at runtime.
    },
});
