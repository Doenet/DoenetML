import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "module";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";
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
 * Build `prototype-inline-worker.html` beside `index.html`: a page drawn
 * with the prototype's single-file build, for
 * `e2e/prototype/inlineWorker.cy.js`. Not when the config is used for a
 * library build: `cypress-vite` bundles each spec file with this config and
 * a `build.lib` of its own, which takes no second input.
 */
function secondPagePlugin(): Plugin {
    return {
        name: "prototype-inline-worker-page",
        config(config) {
            if (config.build?.lib) {
                return;
            }
            return {
                build: {
                    rollupOptions: {
                        input: {
                            main: path.resolve(__dirname, "index.html"),
                            prototypeInlineWorker: path.resolve(
                                __dirname,
                                "prototype-inline-worker.html",
                            ),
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
        standaloneCdnPathsPlugin(),
        secondPagePlugin(),
        viteStaticCopy({
            targets: [
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/index.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                    overwrite: false,
                },
                // The cells core runs in a worker of its own, built apart
                // from the published worker (ADR 0020 in packages/cells-core).
                // The prototype looks for it beside the other worker, at
                // `/doenetml-worker/cells-worker.js` (`doenetCellsWorkerUrl`).
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                    overwrite: false,
                },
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
                        // The bundle is code-split: renderers and the editor
                        // stack live in lazy chunks resolved relative to
                        // doenet-standalone.js, so they must be served beside
                        // it just as a CDN would.
                        path.resolve(__dirname, "../standalone/dist/chunks"),
                    ],
                    dest: "standalone/",
                    overwrite: false,
                },
                // The prototype viewer's standalone bundle, with the cells
                // core's worker beside it, for the host page
                // public/prototype-standalone-page.html.
                {
                    src: path.resolve(
                        __dirname,
                        "../doenetml-prototype/dist-standalone/*",
                    ),
                    dest: "prototype-standalone/",
                    overwrite: false,
                },
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/index.js"),
                        "../*",
                    ),
                    dest: "standalone/doenetml-worker/",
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
        // `public/prototype-cross-origin-page.html` needs `127.0.0.1` too.
        // `localhost` still reaches it, as a browser tries both addresses.
        host: "127.0.0.1",
    },
});
