import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "module";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";
import {
    cellsWorkerTargets,
    legacyWorkerTargets,
} from "../../scripts/worker-files";
const require = createRequire(import.meta.url);
const __dirname = path.dirname(fileURLToPath(import.meta.url));

/** The exact @doenet/standalone version the copied bundle was built as. */
const standaloneVersion: string = JSON.parse(
    fs.readFileSync(
        path.resolve(__dirname, "../standalone/package.json"),
        "utf-8",
    ),
).version as string;

/**
 * Serve the copied `standalone/` files under jsDelivr-style paths, so
 * `e2e/standalone/chunkUrlPinning.cy.js` can prove the bundle's runtime
 * chunk-URL pinning (`packages/standalone/scripts/pin-chunk-urls-plugin.ts`)
 * against the emitted artifact:
 *
 *  - `/npm/@doenet/standalone@<exact version>/<file>` serves `<file>` — the
 *    immutable release URL every pinned reference resolves to.
 *  - Under any other specifier (`@latest`, a range) only the entry
 *    `doenet-standalone.js` is served; everything else answers a hard 404
 *    (hard, because the server's SPA HTML fallback would otherwise answer
 *    200). That models the cache-skew moment the pinning exists for: an
 *    entry cached under a floating tag whose chunk names the edge can no
 *    longer serve. A pinning regression therefore fails the spec's render
 *    assertion as well as its URL assertions.
 *
 * The rewrite is registered ahead of the static middleware for both `vite
 * preview` (how the Cypress e2e runs serve, see
 * TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md) and the dev server.
 */
function standaloneCdnPathsPlugin(): Plugin {
    const cdnPath = /^\/npm\/@doenet\/standalone@([^/]+)(\/.*)$/;
    function rewrite(url: string | undefined): string | null {
        const match = url ? cdnPath.exec(url) : null;
        if (!match) {
            return null;
        }
        const [, spec, rest] = match;
        if (spec === standaloneVersion || rest === "/doenet-standalone.js") {
            return `/standalone${rest}`;
        }
        return null;
    }
    function middleware(
        req: { url?: string },
        res: { statusCode: number; end: (body: string) => void },
        next: () => void,
    ) {
        if (req.url && cdnPath.test(req.url)) {
            const rewritten = rewrite(req.url);
            if (rewritten === null) {
                res.statusCode = 404;
                res.end("Not found under this version specifier");
                return;
            }
            req.url = rewritten;
        }
        next();
    }
    return {
        name: "standalone-cdn-paths",
        configurePreviewServer(server) {
            server.middlewares.use(middleware);
        },
        configureServer(server) {
            server.middlewares.use(middleware);
        },
    };
}

/**
 * Build the other pages beside `index.html`: `legacy.html`, the same page with
 * the viewer of DoenetML 0.7, and `inline-worker.html`, drawn with the
 * single-file build. Not when the config is used for a library build:
 * `cypress-vite` bundles each spec file with this config and a `build.lib` of
 * its own, which takes no second input.
 */
function otherPagesPlugin(): Plugin {
    return {
        name: "other-pages",
        config(config) {
            if (config.build?.lib) {
                return;
            }
            const page = (name: string) => path.resolve(__dirname, name);
            return {
                build: {
                    rollupOptions: {
                        input: {
                            main: page("index.html"),
                            legacy: page("legacy.html"),
                            inlineWorker: page("inline-worker.html"),
                        },
                    },
                },
            };
        },
    };
}

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        standaloneCdnPathsPlugin(),
        otherPagesPlugin(),
        viteStaticCopy({
            targets: [
                ...cellsWorkerTargets(),
                // For legacy.html, which names it.
                ...legacyWorkerTargets(),
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml"),
                        "../fonts/*",
                    ),
                    dest: "fonts/",
                    overwrite: false,
                },
                // Coordinator e2e (public/coordination-*.html): serve
                // @doenet/standalone and its co-located worker same-origin,
                // mimicking a PreTeXt site's layout. (Path-relative rather
                // than require.resolve: the standalone package's exports map
                // only declares the `import` condition.)
                {
                    src: [
                        path.resolve(
                            __dirname,
                            "../standalone/dist/doenet-standalone.js",
                        ),
                        path.resolve(__dirname, "../standalone/dist/style.css"),
                        // The single-file variant, for the two-copies e2e
                        // (public/two-copy-page.html): unlike the code-split
                        // bundle — whose shared chunk URLs the module cache
                        // dedupes — it re-evaluates the whole entry per
                        // import, so one page can hold two live copies.
                        path.resolve(
                            __dirname,
                            "../standalone/dist/doenet-standalone-inline.js",
                        ),
                        path.resolve(
                            __dirname,
                            "../standalone/dist/coordinator.js",
                        ),
                        // The host-page math key strip, for
                        // e2e/prototype/keyboardMathKeyStripHost.cy.js.
                        path.resolve(
                            __dirname,
                            "../standalone/dist/math-key-strip.js",
                        ),
                        // The bundle is code-split: renderers and the editor
                        // stack live in lazy chunks resolved relative to
                        // doenet-standalone.js, so they must be served beside
                        // it just as a CDN would.
                        path.resolve(__dirname, "../standalone/dist/chunks"),
                        // So must its fonts and the core's worker.
                        path.resolve(__dirname, "../standalone/dist/fonts"),
                        path.resolve(
                            __dirname,
                            "../standalone/dist/doenetml-worker",
                        ),
                    ],
                    dest: "standalone/",
                    overwrite: false,
                },
            ],
        }),
    ],
    server: {
        port: 8012,
    },
    preview: {
        // Not the default, `localhost`: where that is `::1` first, as on CI's
        // runners, the server listens there alone, and
        // `public/cross-origin-page.html` needs `127.0.0.1` too.
        // `localhost` still reaches it, as a browser tries both addresses.
        host: "127.0.0.1",
    },
});
