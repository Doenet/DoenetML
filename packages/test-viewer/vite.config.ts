import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import path from "node:path";
import { createRequire } from "module";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
const require = createRequire(import.meta.url);

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    // This page holds both viewers. `@doenet/doenetml` carries its own copy of
    // `@doenet/i18n`, and the prototype and its editor import the package by
    // name: give them that copy, so the page holds one
    // (`npm run check:i18n-instances`).
    resolve: {
        alias: [
            {
                find: /^@doenet\/i18n$/,
                replacement: "@doenet/doenetml/i18n.js",
            },
        ],
    },
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        viteStaticCopy({
            targets: [
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/index.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                },
                // The cells core's worker and WASM, which the prototype's
                // viewer and editor look for there, as in `test-cypress`.
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                },
            ],
        }),
        suppressLogPlugin(),
    ],
    server: {
        host: "0.0.0.0",
        port: 8012,
    },
});
