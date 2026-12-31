import { defineConfig } from "cypress";
import vitePreprocessor from "cypress-vite";
import fs from "fs";
import { version as iframeVersion } from "./package.json";
import {
    serveDoenetmlWorkerPlugin,
    servePrototypeStandalonePlugin,
} from "./serve-doenetml-worker-plugin";

export default defineConfig({
    // Match @doenet/test-cypress's policy: retry twice in CI (runMode), no
    // retries when iterating locally (openMode). The component specs that
    // double-boot the ~32 MB @doenet/standalone bundle (notably
    // DoenetEditor.srcDocRebuildReplay) ride right at the edge of cold CI
    // runners' budget and don't have a logic flake — they have a
    // boot-cost flake. Without this, an unlucky cold start fails the whole
    // job; with it, the second attempt almost always passes against a
    // warmed-up disk cache and V8 isolate.
    retries: {
        runMode: 2,
        openMode: 0,
    },
    component: {
        devServer: {
            framework: "react",
            bundler: "vite",
            viteConfig: {
                define: {
                    // Mirrors the `define` block in vite.config.ts so
                    // `src/index.tsx`'s top-level `IFRAME_VERSION` reference
                    // resolves at cypress dev-server compile time too.
                    IFRAME_VERSION: JSON.stringify(iframeVersion),
                },
                resolve: {
                    // Component specs may import linked workspace packages
                    // (notably @doenet/virtual-keyboard) directly. Dedupe
                    // React so those packages share the same hook dispatcher as
                    // Cypress's React mount runtime.
                    dedupe: ["react", "react-dom"],
                },
                plugins: [
                    // The standalone bundle no longer embeds the core worker —
                    // it loads it from a URL. Because these specs load the
                    // bundle from a Blob URL (below), "next to the bundle" does
                    // not exist and the bundle falls back to
                    // `<origin>/doenetml-worker/index.js`. Serve the built
                    // worker there.
                    serveDoenetmlWorkerPlugin(),
                    // The prototype viewer's standalone bundle, on the cells
                    // core, at /prototype-standalone/.
                    servePrototypeStandalonePlugin(),
                    {
                        // The @doenet/standalone bundle (~32 MB JS, plus a
                        // multi-MB CSS file) is imported as `?raw` and wrapped
                        // in a Blob URL for the iframe. Inlined as a string
                        // literal, the JS bundle exceeds esbuild's parser
                        // limit for string-literal source files. Decode at
                        // runtime instead — the same workaround used in
                        // ../doenetml-legacy/cypress.config.ts for its LSP/worker
                        // bundles.
                        name: "raw-large-bundle",
                        enforce: "pre" as const,
                        load(id: string) {
                            if (
                                /[?&]raw\b/.test(id) &&
                                (id.includes("@doenet/standalone") ||
                                    id.includes("/packages/standalone/"))
                            ) {
                                const filePath = id.replace(/[?#].*$/, "");
                                const content = fs.readFileSync(
                                    filePath,
                                    "utf-8",
                                );
                                const b64 =
                                    Buffer.from(content).toString("base64");
                                // Decode base64 → bytes → UTF-8 string at
                                // runtime. Plain `atob()` returns a Latin-1
                                // string and mangles multi-byte characters
                                // present in the bundled JS, which makes the
                                // resulting Blob fail to evaluate inside the
                                // iframe.
                                return `
                                    const __bin = atob(${JSON.stringify(b64)});
                                    const __bytes = new Uint8Array(__bin.length);
                                    for (let i = 0; i < __bin.length; i++) __bytes[i] = __bin.charCodeAt(i);
                                    export default new TextDecoder("utf-8").decode(__bytes);
                                `;
                            }
                        },
                    },
                ],
                optimizeDeps: {
                    exclude: ["@doenet/standalone"],
                    // Only `DoenetViewer.virtualKeyboard.cy.tsx` pulls these in
                    // (it imports @doenet/virtual-keyboard's source by relative
                    // path), so a `--spec`-narrowed run that skips it leaves a
                    // partial `node_modules/.vite`; the next fuller run then
                    // discovers them mid-flight, re-optimizes, and reloads the
                    // page out from under whatever spec is mounting. Pre-include
                    // them so every run starts from the same set. CI always
                    // begins from a cold cache, so this is local-dev hygiene.
                    include: ["@ariakit/react", "classnames"],
                },
            },
        },
        specPattern: "test/cypress/component/**/*.cy.{js,jsx,ts,tsx}",
        supportFile: "test/cypress/support/component.ts",
        indexHtmlFile: "test/cypress/support/component-index.html",
        setupNodeEvents(on) {
            on("file:preprocessor", vitePreprocessor());
        },
    },
});
