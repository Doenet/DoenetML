// What the TTI layer's scripts share: where things are, the documents and
// how each is interacted with, the networks, and a browser launcher.
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "@playwright/test";
import {
    fixtureText,
    loadFixture,
    packageRoot,
    repoRoot,
} from "../../src/fixtures.mjs";

export { repoRoot, packageRoot };
export const PORT = Number(process.env.TTI_PORT ?? 4180);
export const BASE = `http://localhost:${PORT}`;
/** The documents' text, written for the server's /doc/ (gitignored). */
export const docDir = resolve(packageRoot, "fixtures/generated/tti");
/** Where the scripts write their records (gitignored). */
export const outDir = resolve(packageRoot, ".bench/tti");

/**
 * The documents, and what TTI waits for and does in each: `arm`, the
 * element whose presence (with the core's first view in the store) makes
 * the page ready for input; `interact`, a real key typed into it, or a
 * `movePoint` dispatched as a renderer would. No `arm`: TTI is the first
 * render. `settle`: how long to wait after TTI for MathJax.
 *
 * `drag`: the point a real mouse drags on the pages with no `__rust` to move
 * one through (every page but the bench page); there it is the `arm` too.
 * `check`: the Check Work button of the answer typed into, for the time to
 * the first feedback.
 */
export const DOCS = {
    // Its innermost sections, there only once the document is drawn: the
    // JS viewer's `initializedCallback` can come before its first draw.
    "sample-headed-text": { arm: "section section section" },
    "sample-quadratic-inputs": {
        arm: '[id="a_input"]',
        interact: { type: "key", key: "2" },
    },
    "sample-triangle-medians": {
        arm: ".jxgbox svg",
        interact: { type: "move", target: "A", x: -4, y: 5 },
        // The vertex itself: the first ones are the ends of the segments.
        drag: '.jxgbox svg ellipse[rx="6"]',
    },
    lesson: {
        arm: '[id="mi1_input"]',
        interact: { type: "key", key: "2" },
        check: '[id="mi1_button"]',
    },
    homework: {
        arm: '[id="p3.mi_input"]',
        interact: { type: "key", key: "2" },
        check: '[id="p3.mi_button"]',
    },
    textbook: {
        arm: '[id="set1.p3.mi_input"]',
        interact: { type: "key", key: "2" },
        check: '[id="set1.p3.mi_button"]',
        settle: 3000,
    },
};

/** Write every document's text where the server serves it. */
export function writeDocs() {
    mkdirSync(docDir, { recursive: true });
    for (const name of Object.keys(DOCS))
        writeFileSync(
            resolve(docDir, `${name}.doenet`),
            fixtureText(loadFixture(name)),
        );
}

const FAST_4G = {
    latency: 170,
    downloadThroughput: 9e6 / 8,
    uploadThroughput: 1.5e6 / 8,
};

/** For CDP's `Network.emulateNetworkConditions`: latency in ms, bytes/s.
 * It shapes each request, not packets (no slow start): a lower bound. */
export const NETWORKS = {
    none: null,
    fast4g: FAST_4G,
    // With a CPU of its own (`NETWORK_CPU`): the phone the targets are for.
    phone: FAST_4G,
    slow4g: {
        latency: 150,
        downloadThroughput: 1.6e6 / 8,
        uploadThroughput: 750e3 / 8,
    },
};

/** How many times slower the CPU is on a network, where `CPU` doesn't say. */
export const NETWORK_CPU = { phone: 4 };

/** The same server by another name, so another origin: where the `cdn` page
 * loads the bundle from. */
export const CDN_BASE = `http://127.0.0.1:${PORT}`;

/** Chromium (`BENCH_CHROMIUM` as in the browser layer), through the
 * machine's proxy when it has one: MathJax comes from jsDelivr. */
export function launch() {
    const proxy = process.env.HTTPS_PROXY;
    return chromium.launch({
        ...(process.env.BENCH_CHROMIUM
            ? { executablePath: process.env.BENCH_CHROMIUM }
            : {}),
        ...(proxy
            ? { proxy: { server: proxy, bypass: "localhost,127.0.0.1" } }
            : {}),
    });
}

/** A context that trusts the proxy's certificate authority. */
export function newContext(browser) {
    return browser.newContext({
        ignoreHTTPSErrors: !!process.env.HTTPS_PROXY,
        viewport: { width: 1000, height: 800 },
    });
}
