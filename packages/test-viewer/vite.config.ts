import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
import {
    cellsWorkerTargets,
    legacyWorkerTargets,
} from "../../scripts/worker-files";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        viteStaticCopy({
            targets: [...cellsWorkerTargets(), ...legacyWorkerTargets()],
        }),
        suppressLogPlugin(),
    ],
    server: {
        host: "0.0.0.0",
        port: 8012,
    },
});
