import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { viteStaticCopy } from "vite-plugin-static-copy";
import {
    BUNDLED_TYPES,
    checkDeclarations,
} from "../../scripts/check-declarations";
import { createPackageJsonTransformer } from "../../scripts/transform-package-json";
import { version } from "./package.json";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
import { noJsCorePlugin } from "../../scripts/published-build-guard";
import { serveDoenetmlWorkerPlugin } from "./serve-doenetml-worker-plugin";

/**
 * Bare package names that will not be bundled into the library. These become
 * peerDependencies in the published dist/component/package.json.
 */
const EXTERNAL_PACKAGES = ["react", "react-dom", "better-react-mathjax"];

/**
 * Rollup `external` predicate. Unlike a plain string array, this also matches
 * subpath imports (e.g. react/jsx-runtime, react/jsx-dev-runtime, react-dom/client),
 * which must be externalized too so the consuming app provides a single React
 * instance. Bundling them causes a duplicate-React "dispatcher" mismatch.
 */
function isExternal(id: string): boolean {
    return EXTERNAL_PACKAGES.some(
        (pkg) => id === pkg || id.startsWith(pkg + "/"),
    );
}

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        dts({
            rollupTypes: true,
            // As in `packages/doenetml/vite.config.ts`: the private packages'
            // types, and the viewer's, are written into the declarations,
            // which otherwise import them from paths in this repository.
            pathsToAliases: false,
            bundledPackages: ["@doenet/doenetml", ...BUNDLED_TYPES],
            afterBuild: () => checkDeclarations("dist/component", isExternal),
        }),
        viteStaticCopy({
            targets: [
                {
                    src: "package.json",
                    dest: "./",
                    transform: createPackageJsonTransformer({
                        externalDeps: EXTERNAL_PACKAGES,
                        targetDir: "dist/component",
                    }),
                },
                { src: "README.md", dest: "./" },
            ],
        }),
        suppressLogPlugin(),
        noJsCorePlugin(),
        // Dev-server only: serve the externalized core worker at
        // `/doenetml-worker/*` so the Blob-URL dev harness in
        // `src/test-main.tsx` can load it (see the plugin for details).
        serveDoenetmlWorkerPlugin(),
    ],
    server: {
        host: "0.0.0.0",
    },
    build: {
        minify: false,
        outDir: "dist/component",
        sourcemap: true,
        assetsInlineLimit: 0,
        lib: {
            entry: "./src/index.tsx",
            fileName: "index",
            formats: ["es"],
            cssFileName: "style",
        },
        rollupOptions: {
            external: isExternal,
        },
    },
    define: {
        "process.env.NODE_ENV": '"production"',
        // Load-bearing, not just informational: this is `latestDoenetmlVersion`
        // in `src/index.tsx`, the `@doenet/standalone@<version>` a host that
        // names no version gets. A build carrying a stale one would point every
        // embed at the previous release's bundle. Hence `package.json` among
        // this build's declared wireit inputs — a version bump has to rebuild.
        IFRAME_VERSION: JSON.stringify(version),
    },
});
