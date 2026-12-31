/**
 * Renders documents in the two viewers of the Cypress host page
 * (`src/CypressTest.tsx`): the JavaScript viewer (`DoenetViewer` on the
 * JavaScript core) and the prototype viewer (`usePrototype`, on the cells
 * core), each in a fresh page of a fixed 1000×800 viewport at
 * deviceScaleFactor 1.
 *
 * MathJax is served from this checkout's `node_modules` (`@mathjax/src`'s
 * bundle and the newcm font, the version the viewers ask the CDN for), and
 * every other off-origin request is refused, so a run is the same offline as
 * on.
 */
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { REPO } from "./corpus.mjs";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

export const VIEWPORT = { width: 1000, height: 800 };
export const VIEWERS = ["js", "prototype"];

const extractSource = fs.readFileSync(
    new URL("./extract.js", import.meta.url),
    "utf8",
);

const MATHJAX_DIR = path.join(REPO, "node_modules/@mathjax/src/bundle");
const MATHJAX_FONT_DIR = path.join(
    REPO,
    "node_modules/@mathjax/mathjax-newcm-font",
);
const CONTENT_TYPES = {
    ".js": "application/javascript",
    ".json": "application/json",
    ".woff2": "font/woff2",
    ".woff": "font/woff",
    ".css": "text/css",
};

/** The local file for a MathJax CDN url, or null. */
function mathjaxFile(url) {
    let m = /\/mathjax@[^/]+\/(.+)$/.exec(url.pathname);
    if (m) return path.join(MATHJAX_DIR, m[1]);
    m = /\/@mathjax\/mathjax-newcm-font@[^/]+\/(.+)$/.exec(url.pathname);
    if (m) return path.join(MATHJAX_FONT_DIR, m[1]);
    return null;
}

/**
 * What the PreFigure build service answers in the harness: one fixed
 * diagram, whatever the markup. A viewer races the service against the
 * PreFigure module it imports from the CDN (`prefigureRuntime.ts`,
 * `firstSuccessful`); with both refused, the error it draws is the one
 * that fails last, which varies from run to run, so a PreFigure diagram
 * (a chart among them) differed by its error text alone. The service
 * answered, both viewers draw this diagram
 * on every run (the module and diagcess are stubs too, below). What a
 * diagram looks like is PreFigure's, not the viewers': the lock compares
 * what the viewers draw around it.
 */
const PREFIGURE_BUILD = "https://prefigure.doenet.org/build";
const PREFIGURE_STUB = JSON.stringify({
    svg: '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200" viewBox="0 0 300 200"><rect x="1" y="1" width="298" height="198" fill="none" stroke="black"/><text x="150" y="105" text-anchor="middle">diagram</text></svg>',
    annotationsXml: "",
});
/** The accessibility script a PreFigure diagram loads (diagcess), as a
 * stub with its API (`DiagcessApi` in `prefigureDiagcess.ts`) that does
 * nothing: the real one isn't installed here, and refused, it fails in
 * each viewer at a time of its own. */
const DIAGCESS_SCRIPT = /^\/npm\/diagcess@[^/]+\/dist\/diagcess\.js$/;
const DIAGCESS_STUB = "window.diagcess = { Base: { molMap: {}, init() {} } };";
/** The PreFigure module a viewer imports from the CDN to build diagrams
 * in the page, as a stub whose start-up fails with one fixed message, so
 * the build service's answer is the one drawn, on every run. */
const PREFIGURE_MODULE = /^\/npm\/@doenet\/prefigure@[^/]+\/prefigure\.js$/;
const PREFIGURE_MODULE_STUB = `export async function initPrefigure() {
    throw new Error("PreFigure's runtime is not served in the parity harness");
}
export async function compilePrefigure() {
    throw new Error("PreFigure's runtime is not served in the parity harness");
}`;
const CORS = {
    "access-control-allow-origin": "*",
    "access-control-allow-headers": "content-type",
    "access-control-allow-methods": "POST, OPTIONS",
};

async function routeOffOrigin(context, base, blocked) {
    const origin = new URL(base).origin;
    await context.route("**/*", async (route) => {
        const url = new URL(route.request().url());
        if (url.origin === origin || url.protocol === "data:") {
            return route.continue();
        }
        if (
            url.origin === "https://cdn.jsdelivr.net" &&
            DIAGCESS_SCRIPT.test(url.pathname)
        ) {
            return route.fulfill({
                status: 200,
                body: DIAGCESS_STUB,
                headers: { ...CORS, "content-type": "application/javascript" },
            });
        }
        if (
            url.origin === "https://cdn.jsdelivr.net" &&
            PREFIGURE_MODULE.test(url.pathname)
        ) {
            return route.fulfill({
                status: 200,
                body: PREFIGURE_MODULE_STUB,
                headers: { ...CORS, "content-type": "application/javascript" },
            });
        }
        if (url.origin + url.pathname === PREFIGURE_BUILD) {
            return route.request().method() === "OPTIONS"
                ? route.fulfill({ status: 204, headers: CORS })
                : route.fulfill({
                      status: 200,
                      body: PREFIGURE_STUB,
                      headers: { ...CORS, "content-type": "application/json" },
                  });
        }
        const file = mathjaxFile(url);
        if (file && fs.existsSync(file)) {
            return route.fulfill({
                status: 200,
                body: fs.readFileSync(file),
                headers: {
                    "content-type":
                        CONTENT_TYPES[path.extname(file)] ??
                        "application/octet-stream",
                    "access-control-allow-origin": "*",
                },
            });
        }
        blocked.add(url.origin + url.pathname);
        return route.abort();
    });
}

const HIDE_HEADER = `#root > div > div:first-child { display: none !important; }
*, *::before, *::after { caret-color: transparent !important;
  transition: none !important; animation: none !important; }
#virtual-keyboard-tray:not(.open) { visibility: hidden !important; }`;
// A closed keyboard tray is fixed at the bottom and translated below the
// window, so a reader never sees it; but a full-page capture lays fixed
// elements out against the 800px viewport, so on a taller page the closed
// tray and its keys land in the picture at y≈800. Hidden when closed, in
// both viewers; an open tray is still drawn.

/**
 * Wait until the viewer has drawn a document and has stopped changing:
 * no mutation for `quietMs`, fonts loaded, and MathJax idle.
 */
async function settle(page, viewer, { timeout = 20000, quietMs = 700 } = {}) {
    const selector =
        viewer === "prototype" ? ".doenet-document" : ".doenet-viewer";
    await page.waitForSelector(selector, { timeout, state: "attached" });
    await page.evaluate(
        async ({ timeout, quietMs }) => {
            const start = Date.now();
            const target = document.querySelector("#root") ?? document.body;
            let last = Date.now();
            const obs = new MutationObserver(() => {
                last = Date.now();
            });
            obs.observe(target, {
                subtree: true,
                childList: true,
                attributes: true,
                characterData: true,
            });
            while (Date.now() - start < timeout) {
                await new Promise((r) => setTimeout(r, 100));
                const mj = window.MathJax;
                const mjBusy =
                    mj?.startup?.document?.processed === false ||
                    /\\\(|\\\[/.test(target.innerText);
                // A code editor's preview (`.viewer`) mounts its own viewer
                // after the page's: JS's lazy-loaded EditorViewer takes
                // about a second longer than the prototype's, so a page can
                // be quiet before it arrives. Wait for it.
                const previewBusy = !!target.querySelector(
                    ".viewer:not(:has(.doenet-viewer))",
                );
                if (Date.now() - last > quietMs && !mjBusy && !previewBusy)
                    break;
            }
            obs.disconnect();
            await document.fonts.ready;
        },
        { timeout, quietMs },
    );
}

/**
 * Render `doc` in `viewer`; returns `{ nodes, page, png, errors }` (or
 * `{ failed }`). The png is the viewer region (the page under the host's
 * header).
 */
export async function renderOne(context, base, doc, viewer) {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e.message).slice(0, 300)));
    page.on("console", (m) => {
        if (m.type() === "error") errors.push(m.text().slice(0, 300));
    });
    try {
        await page.goto(base, { waitUntil: "load" });
        await page.addStyleTag({ content: HIDE_HEADER });
        await page.waitForSelector("#root > div", {
            timeout: 20000,
            state: "attached",
        });
        // Load every font face the page declares before the document is
        // drawn: MathJax scales each expression to the surrounding text's
        // ex-height when it typesets it, so an expression typeset before the
        // text's web font arrives is scaled to the fallback font's (16.6px
        // instead of 19.4px), in either viewer, as a race. The prototype's
        // stylesheet isn't loaded yet, and declares faces of its own:
        // `loadPrototypeRenderer` in `src/CypressTest.tsx` loads those before
        // it draws the document.
        await page.evaluate(async () => {
            await Promise.allSettled([...document.fonts].map((f) => f.load()));
            await document.fonts.ready;
        });
        await page.evaluate(
            ({ doenetML, usePrototype }) =>
                window.postMessage({ doenetML, usePrototype }, "*"),
            { doenetML: doc.doenetML, usePrototype: viewer === "prototype" },
        );
        await settle(page, viewer);
        const extracted = await page.evaluate(
            `(${extractSource.replace(/^[\s\S]*?(function extractDocument)/, "$1")})(${JSON.stringify({ unwrapComposites: true })})`,
        );
        // a clip of the full page rather than an element screenshot, which
        // waits for the element to be stable and visible and can time out
        const box = await page.evaluate(() => {
            const r = document
                .querySelector("#root > div")
                .getBoundingClientRect();
            return {
                x: Math.max(0, r.left + scrollX),
                y: Math.max(0, r.top + scrollY),
                width: Math.max(1, Math.ceil(r.width)),
                height: Math.max(1, Math.ceil(r.height)),
            };
        });
        const png = await page.screenshot({
            clip: box,
            fullPage: true,
            animations: "disabled",
            timeout: 15000,
        });
        return { ...extracted, png, errors };
    } catch (e) {
        return { failed: String(e.message).split("\n")[0], errors };
    } finally {
        await page.close();
    }
}

/** A browser and `jobs` contexts, each with the routing set up. */
export async function openBrowser(base, jobs) {
    // PARITY_CHROMIUM: a Chromium to use instead of Playwright's own
    // download (a container that pre-installs one at another revision).
    const executablePath = process.env.PARITY_CHROMIUM || undefined;
    const browser = await chromium.launch({ executablePath });
    const blocked = new Set();
    const contexts = [];
    for (let i = 0; i < jobs; i++) {
        const context = await browser.newContext({
            viewport: VIEWPORT,
            deviceScaleFactor: 1,
            reducedMotion: "reduce",
            colorScheme: "light",
            locale: "en-US",
            timezoneId: "UTC",
        });
        await routeOffOrigin(context, base, blocked);
        contexts.push(context);
    }
    return { browser, contexts, blocked };
}
