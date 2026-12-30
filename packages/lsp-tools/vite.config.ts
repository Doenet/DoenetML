/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";
// The principle tags (`docs/principles/`), read by the worker's registry, so
// a test of the editor is tagged as the worker's tests are:
// `{ tags: principle("EDITOR-2.1") }`, with `principle` from `test/principle.ts`.
import { principleTagDefinitions } from "../doenetml-worker-javascript/src/test/principles/registry";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [ignoreWireitCachesPlugin(), dts({ pathsToAliases: false })],
    resolve: {
        // The package `decode-named-character-reference` imported by `micromark-util-decode-string`
        // which is imported by `mdast-util-to-markdown` defaults to using the browser's DOM to compute
        // named character references. Workers don't have access to the DOM. If we want to use this package
        // from a worker, we need to specify the `worker` condition so it loads from the package's `"exports": { "worker": ... }`
        conditions: ["worker"],
    },
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: "./src/index.ts",
            fileName: "index",
            formats: ["es"],
        },
        rollupOptions: {
            external: [
                /@doenet\/parser/,
                /@doenet\/static-assets/,
                /vscode-languageserver-protocol/,
                /vscode-languageserver/,
                /vscode-jsonrpc/,
            ],
        },
    },
    test: {
        // Tags are strict: a test tagged with anything else fails.
        tags: principleTagDefinitions(),
    },
});
