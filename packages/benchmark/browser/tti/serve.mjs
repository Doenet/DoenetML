// A deployed-host server for the prototype's bench page: brotli at q11
// (precompressed once, at startup), ETag + 304 revalidation, content-hashed
// assets immutable, everything else `no-cache`. COOP/COEP as serve.mjs.
// Usage: node browser/tti/serve.mjs   (TTI_PORT, default 4180)
// PAGE_DIR replaces the viewer page's build (default browser/rust-viewer/dist);
// WORKER_DIR the cells worker's (default packages/doenetml-worker/dist-cells),
// to measure another build of the wasm; STANDALONE_DIR the
// standalone bundle's (default packages/standalone/dist). /tti/ serves this directory (the
// embed pages), /doc/ the documents (common.mjs).
import { createServer } from "node:http";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { createHash } from "node:crypto";
import { basename, extname, join, resolve } from "node:path";
import { brotliCompressSync, constants } from "node:zlib";

import {
    PORT,
    docDir,
    packageRoot,
    repoRoot as repo,
    writeDocs,
} from "./common.mjs";
writeDocs();
const WORKER_DIR = resolve(
    process.env.WORKER_DIR ??
        resolve(repo, "packages/doenetml-worker/dist-cells"),
);
const ROOTS = [
    ["/doenetml-worker/", WORKER_DIR],
    [
        "/rust/",
        resolve(
            process.env.PAGE_DIR ??
                resolve(packageRoot, "browser/rust-viewer/dist"),
        ),
    ],
    [
        "/standalone/",
        resolve(
            process.env.STANDALONE_DIR ??
                resolve(repo, "packages/standalone/dist"),
        ),
    ],
    ["/tti/", resolve(packageRoot, "browser/tti")],
    ["/doc/", docDir],
];
const TYPES = {
    ".html": "text/html",
    ".js": "text/javascript",
    ".mjs": "text/javascript",
    ".css": "text/css",
    ".wasm": "application/wasm",
    ".json": "application/json",
    ".ftl": "text/plain",
    ".svg": "image/svg+xml",
    ".woff2": "font/woff2",
    ".woff": "font/woff",
    ".ttf": "font/ttf",
    ".png": "image/png",
    ".doenet": "text/plain; charset=utf-8",
};
const COMPRESSIBLE = new Set([
    ".html",
    ".js",
    ".mjs",
    ".css",
    ".wasm",
    ".json",
    ".ftl",
    ".svg",
    ".doenet",
]);
const cache = new Map();
function entry(file) {
    const mtime = statSync(file).mtimeMs;
    let e = cache.get(file);
    if (!e || e.mtime !== mtime) {
        const raw = readFileSync(file);
        e = {
            mtime,
            raw,
            etag:
                '"' +
                createHash("sha1").update(raw).digest("hex").slice(0, 16) +
                '"',
            br: COMPRESSIBLE.has(extname(file))
                ? brotliCompressSync(raw, {
                      params: {
                          [constants.BROTLI_PARAM_QUALITY]: 11,
                          [constants.BROTLI_PARAM_SIZE_HINT]: raw.length,
                      },
                  })
                : null,
        };
        cache.set(file, e);
    }
    return e;
}
// Precompress everything up front, as a host does at build time (brotli
// q11 of the wasm and the standalone build: a few minutes).
console.log("precompressing…");
for (const [, dir] of ROOTS) {
    if (!existsSync(dir)) continue;
    for (const f of readdirSync(dir, { recursive: true })) {
        const p = resolve(dir, f);
        if (statSync(p).isFile() && !p.endsWith(".map")) entry(p);
    }
}
createServer((req, res) => {
    const url = decodeURIComponent(new URL(req.url, "http://x").pathname);
    if (url === "/health") return res.end("ok");
    for (const [prefix, dir] of ROOTS) {
        if (!url.startsWith(prefix)) continue;
        let file = resolve(dir, "." + url.slice(prefix.length - 1));
        if (!file.startsWith(dir)) break;
        if (existsSync(file) && statSync(file).isDirectory())
            file = join(file, "index.html");
        // The worker by the name it is shipped under.
        if (dir === WORKER_DIR && basename(file) === "index.js")
            file = join(dir, "cells-worker.js");
        if (!existsSync(file)) continue;
        const e = entry(file);
        const immutable =
            url.startsWith("/rust/assets/") ||
            (url.startsWith("/standalone/") &&
                /-[A-Za-z0-9_-]{8}\.(js|css|woff2?)$|\/doenetml-worker\/[A-Za-z0-9_-]{8}\//.test(
                    url,
                ));
        const headers = {
            "content-type": TYPES[extname(file)] ?? "application/octet-stream",
            "cache-control": immutable
                ? "public, max-age=31536000, immutable"
                : "no-cache",
            etag: e.etag,
            vary: "Accept-Encoding",
            "cross-origin-opener-policy": "same-origin",
            "cross-origin-embedder-policy": "require-corp",
            "cross-origin-resource-policy": "same-origin",
            "timing-allow-origin": "*",
        };
        if (req.headers["if-none-match"] === e.etag) {
            res.writeHead(304, headers);
            return res.end();
        }
        const br = e.br && /\bbr\b/.test(req.headers["accept-encoding"] ?? "");
        const body = br ? e.br : e.raw;
        res.writeHead(200, {
            ...headers,
            ...(br ? { "content-encoding": "br" } : {}),
            "content-length": body.length,
        });
        return res.end(body);
    }
    res.writeHead(404).end(`not found: ${url}`);
}).listen(PORT, () => console.log(`load server on :${PORT}`));
