import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { viteStaticCopy } from "vite-plugin-static-copy";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "module";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";
const require = createRequire(import.meta.url);
const __dirname = path.dirname(fileURLToPath(import.meta.url));

// `VITE_DOENET_VIEWER=prototype` builds the preview with the prototype
// viewer in place of `@doenet/doenetml`'s (`src/preview-window/viewer.ts`).
// Build `@doenet/doenetml-prototype` first.
const usePrototype = process.env.VITE_DOENET_VIEWER === "prototype";

// https://vitejs.dev/config/
export default defineConfig({
    resolve: {
        alias: usePrototype
            ? [
                  {
                      find: /^\.\/viewer$/,
                      replacement: path.join(
                          __dirname,
                          "src/preview-window/viewer-prototype.ts",
                      ),
                  },
              ]
            : [],
    },
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        viteStaticCopy({
            targets: [
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml"),
                        "../fonts/*",
                    ),
                    dest: "fonts/",
                },
            ],
        }),
    ],
    root: "./src/preview-window",
    base: "./",
    build: {
        outDir: path.join(__dirname, "extension", "build", "preview-window"),
        rollupOptions: {
            output: {
                entryFileNames: `assets/[name].js`,
                chunkFileNames: `assets/[name].js`,
                assetFileNames: `assets/[name].[ext]`,
            },
        },
    },
});
