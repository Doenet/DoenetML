import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { Plugin } from "vite";

const HERE = path.dirname(fileURLToPath(import.meta.url));

const MIME: Record<string, string> = {
    ".js": "text/javascript",
    ".mjs": "text/javascript",
    ".map": "application/json",
    ".wasm": "application/wasm",
};

/**
 * `rel` in the first of `roots` that has it as a file, kept inside that root;
 * `null` if none does.
 */
function workerFile(rel: string, roots: string[]): string | null {
    for (const root of roots) {
        const file = path.join(root, rel);
        if (
            file.startsWith(root + path.sep) &&
            fs.existsSync(file) &&
            !fs.statSync(file).isDirectory()
        ) {
            return file;
        }
    }
    return null;
}

/**
 * Dev-server plugin that serves the externalized core worker at
 * `/doenetml-worker/*`, and the cells core's worker beside it
 * (`cells-worker.js` and `cells_wasm_bg.wasm`, from
 * `@doenet/doenetml-worker`'s `dist-cells/`), as a bundle built on the
 * prototype viewer ships them.
 *
 * The `@doenet/standalone` bundle no longer embeds the core worker — it loads
 * it from a URL. Both the dev harness (`src/test-main.tsx`) and the Cypress
 * component specs load the bundle from a Blob URL, so "next to the bundle"
 * does not exist and `doenetml-external-worker.ts` falls back to
 * `<origin>/doenetml-worker/index.js` (resolved against `document.baseURI`).
 * This middleware serves the built worker there so that fallback resolves.
 *
 * Not needed in production: on npm/CDN the `doenetml-worker/` directory is
 * served next to the bundle and resolved relative to the bundle URL.
 */
export function serveDoenetmlWorkerPlugin(): Plugin {
    const workerDist = path.resolve(HERE, "../doenetml-worker/dist");
    const cellsDist = path.resolve(HERE, "../doenetml-worker/dist-cells");
    return {
        name: "serve-doenetml-worker",
        configureServer(server) {
            server.middlewares.use("/doenetml-worker", (req, res, next) => {
                const rel = (req.url ?? "")
                    .replace(/[?#].*$/, "")
                    .replace(/^\/+/, "");
                const file = workerFile(rel || "index.js", [
                    workerDist,
                    cellsDist,
                ]);
                if (file === null) return next();
                res.setHeader(
                    "content-type",
                    MIME[path.extname(file)] ?? "application/octet-stream",
                );
                fs.createReadStream(file).pipe(res);
            });
        },
    };
}

/**
 * Dev-server plugin that serves the prototype viewer's standalone bundle
 * (`@doenet/doenetml-prototype`'s `dist-standalone/`, built by its
 * `build:standalone`) at `/prototype-standalone/*`, with the cells core's
 * worker beside it, as a host serves it: the component specs load it as
 * `standaloneUrl` (`DoenetViewer.prototypeBundle.cy.tsx`).
 */
export function servePrototypeStandalonePlugin(): Plugin {
    const bundleDist = path.resolve(
        HERE,
        "../doenetml-prototype/dist-standalone",
    );
    const mime: Record<string, string> = { ...MIME, ".css": "text/css" };
    return {
        name: "serve-prototype-standalone",
        configureServer(server) {
            server.middlewares.use(
                "/prototype-standalone",
                (req, res, next) => {
                    const rel = (req.url ?? "")
                        .replace(/[?#].*$/, "")
                        .replace(/^\/+/, "");
                    const file = path.join(bundleDist, rel);
                    if (
                        !file.startsWith(bundleDist) ||
                        !fs.existsSync(file) ||
                        fs.statSync(file).isDirectory()
                    ) {
                        return next();
                    }
                    res.setHeader(
                        "content-type",
                        mime[path.extname(file)] ?? "application/octet-stream",
                    );
                    fs.createReadStream(file).pipe(res);
                },
            );
        },
    };
}
