// Static servers for the browser harness: the JS core's page with the 0.7
// viewer's bundle (legacy-viewer/) on one port, and the new viewer's page
// (rust-viewer/, with the cells core's worker, which it loads from
// /doenetml-worker/) on another. `serve` can also serve a build as a host
// would (`DEPLOYED`: hashed assets cached for good, the page revalidated)
// and compressed, which the cells viewer's trace and load layers used
// before it was removed.
// Started by Playwright (see playwright.config.ts) or by hand:
// `node browser/serve.mjs`.
import { createServer } from "node:http";
import { createReadStream, existsSync, readFileSync, statSync } from "node:fs";
import { basename, extname, join, normalize, resolve } from "node:path";
import { brotliCompressSync, constants, gzipSync } from "node:zlib";
import { repoRoot } from "../src/fixtures.mjs";

export const JS_PORT = 4174;
export const RUST_PORT = 4175;
const TYPES = {
    ".html": "text/html",
    ".js": "text/javascript",
    ".mjs": "text/javascript",
    ".css": "text/css",
    ".wasm": "application/wasm",
    ".json": "application/json",
    ".map": "application/json",
    ".ftl": "text/plain",
    ".svg": "image/svg+xml",
    ".woff2": "font/woff2",
    ".woff": "font/woff",
    ".ttf": "font/ttf",
    ".png": "image/png",
    ".doenet": "text/plain; charset=utf-8",
};

/** No caching at all. */
const NO_STORE = () => "no-store";
/** A deployed build: content-hashed assets forever, everything else revalidated. */
const DEPLOYED = (url) =>
    url.startsWith("/assets/")
        ? "public, max-age=31536000, immutable"
        : "no-cache";

/** The types worth compressing: everything here but the fonts and images,
 * which are compressed already. */
const COMPRESSIBLE = new Set([
    ".html",
    ".js",
    ".mjs",
    ".css",
    ".wasm",
    ".json",
    ".map",
    ".ftl",
    ".svg",
    ".doenet",
]);

/** Each file's compressed bodies, made once per version of the file (a
 * host precompresses at build time; brotli at its highest quality, as
 * static hosts do, takes seconds on the wasm, so the load layer makes an
 * unmeasured visit first). */
const compressed = new Map();

/** The encoding to send `file` in, and its body, or null to send it as is. */
function encode(file, acceptEncoding) {
    if (!COMPRESSIBLE.has(extname(file))) return null;
    const accepts = (acceptEncoding ?? "").split(",").map((e) => e.trim());
    const encoding = accepts.some((e) => e.startsWith("br"))
        ? "br"
        : accepts.some((e) => e.startsWith("gzip"))
          ? "gzip"
          : null;
    if (!encoding) return null;
    const mtime = statSync(file).mtimeMs;
    let entry = compressed.get(file);
    if (entry?.mtime !== mtime) compressed.set(file, (entry = { mtime }));
    entry[encoding] ??=
        encoding === "br"
            ? brotliCompressSync(readFileSync(file), {
                  params: { [constants.BROTLI_PARAM_QUALITY]: 11 },
              })
            : gzipSync(readFileSync(file), { level: 9 });
    return { encoding, body: entry[encoding] };
}

/** Serve `roots` (url prefix -> directory), cached as `cache` says, and
 * compressed when `compress` is set. */
function serve(port, roots, cache = NO_STORE, compress = false) {
    createServer((req, res) => {
        const url = decodeURIComponent(new URL(req.url, "http://x").pathname);
        if (url === "/health") return res.end("ok");
        for (const [prefix, dir] of roots) {
            if (!url.startsWith(prefix)) continue;
            let file = resolve(
                dir,
                "." + normalize("/" + url.slice(prefix.length)),
            );
            if (!file.startsWith(resolve(dir))) break;
            if (existsSync(file) && statSync(file).isDirectory())
                file = join(file, "index.html");
            // The worker by the name it is shipped under.
            if (dir === cellsWorkerDir && basename(file) === "index.js")
                file = join(dir, "cells-worker.js");
            // A later root with the same prefix may hold it.
            if (!existsSync(file)) continue;
            const headers = {
                "content-type":
                    TYPES[extname(file)] ?? "application/octet-stream",
                "cache-control": cache(url),
                "cross-origin-opener-policy": "same-origin",
                "cross-origin-embedder-policy": "require-corp",
            };
            const encoded =
                compress && encode(file, req.headers["accept-encoding"]);
            if (encoded) {
                res.writeHead(200, {
                    ...headers,
                    "content-encoding": encoded.encoding,
                    "content-length": encoded.body.length,
                    vary: "Accept-Encoding",
                });
                return res.end(encoded.body);
            }
            res.writeHead(200, headers);
            return createReadStream(file).pipe(res);
        }
        res.writeHead(404).end(`not found: ${url}`);
    }).listen(port);
}

const cellsWorkerDir = resolve(repoRoot, "packages/doenetml-worker/dist-cells");
const here = resolve(new URL(".", import.meta.url).pathname);
serve(JS_PORT, [
    ["/standalone/", resolve(here, "legacy-viewer/dist")],
    ["/", here],
]);
serve(RUST_PORT, [
    ["/doenetml-worker/", cellsWorkerDir],
    ["/rust/", resolve(here, "rust-viewer/dist")],
]);
console.log(`JS core page on :${JS_PORT}, cells core page on :${RUST_PORT}`);
