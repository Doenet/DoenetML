import { defineConfig } from "vite";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import dts from "vite-plugin-dts";
import { noJsCorePlugin } from "../../scripts/published-build-guard";
const __dirname = path.dirname(fileURLToPath(import.meta.url));

// https://vitejs.dev/config/
export default defineConfig({
    plugins: [
        dts({ rollupTypes: true, exclude: ["./src/preview-window/**/*"] }),
        noJsCorePlugin(),
    ],
    base: "./",
    build: {
        outDir: path.join(__dirname, "extension", "build", "extension"),
        minify: false,
        sourcemap: true,
        lib: {
            entry: "./src/extension/index.ts",
            fileName: "index",
            formats: ["cjs"],
        },
        rollupOptions: {
            external: ["vscode", "vscode-languageserver/node"],
        },
    },
});
