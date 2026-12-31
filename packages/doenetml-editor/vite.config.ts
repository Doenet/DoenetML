import react from "@vitejs/plugin-react";
import * as path from "node:path";
import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";

/**
 * Whether an import is left for the bundle that takes this package in: every
 * package is, the `@doenet/*` ones among them. This package is private and is
 * only ever bundled into a viewer, which has `@doenet/i18n`, `@doenet/utils`
 * and the rest itself; a copy here would be a second one in that bundle
 * (`npm run check:i18n-instances` fails on the first of those). Stylesheets
 * are not: `dist/style.css` holds them.
 */
function isExternal(id: string) {
    return (
        !id.startsWith(".") &&
        !id.startsWith("\0") &&
        !path.isAbsolute(id) &&
        !id.endsWith(".css")
    );
}

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        dts({
            rollupTypes: false,
            // `@doenet/*` stays a package name in the declarations, as in
            // `packages/doenetml-legacy/vite.config.ts`.
            pathsToAliases: false,
        }),
        suppressLogPlugin(),
    ],
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                // The editor.
                index: "./src/index.ts",
                // What a viewer shares with it (`src/viewer-utils.ts`).
                "viewer-utils": "./src/viewer-utils.ts",
                "source-navigation": "./src/source-navigation.ts",
                "mathjax-tab-order": "./src/mathjax-tab-order.ts",
            },
            formats: ["es"],
            cssFileName: "style",
        },
        rollupOptions: { external: isExternal },
    },
});
