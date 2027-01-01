import { defineConfig } from "cypress";
import vitePreprocessor from "cypress-vite";
import fs from "fs";
import path from "path";
import { fileURLToPath } from "url";
import { version as doenetmlVersion } from "./package.json";
// @ts-ignore - a JavaScript module
import { e2eConfig } from "../test-cypress/cypress.e2e.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
// `@doenet/codemirror`'s source entry point, in both forms this config needs
// it: relative to the Vite root — this package directory — for
// `optimizeDeps.entries`, which reads it as a glob, and absolute for the
// `resolve.alias` below. An `entries` glob that matches nothing is silent, so
// fail loudly here instead if the path ever stops resolving.
const codemirrorSrcEntry = "../codemirror/src/index.ts";
const codemirrorSrc = path.resolve(__dirname, codemirrorSrcEntry);
if (!fs.existsSync(codemirrorSrc)) {
    throw new Error(
        `optimizeDeps.entries and resolve.alias point at ` +
            `"${codemirrorSrcEntry}", which does not exist. Without it the ` +
            "editor's dependencies go undiscovered until a spec imports " +
            "them, and the re-optimization reloads the page mid-spec " +
            "(#1735). Update the path.",
    );
}

export default defineConfig({
    // Match the policy `@doenet/test-cypress`, `@doenet/docs-cypress` and
    // `@doenet/doenetml-iframe` already set: retry twice in CI (runMode), never
    // when iterating locally (openMode). Without it a single flake failed the
    // whole `doenetml-cypress` job — which is how both #1612 (a hover
    // re-dispatch race) and #1719 (a viewer that never renders inside the
    // test's wait on a cold 2-core runner) took CI down. Neither looks like a
    // wrong assertion: both fail all-or-nothing at the full timeout, and
    // neither reproduces locally. Retrying is a safety net, not a diagnosis:
    // a spec that fails every attempt still fails the job, and the
    // `printAppConsole` task below is what says why.
    retries: {
        runMode: 2,
        openMode: 0,
    },
    // The viewer's specs in the browser, on a page of `packages/test-cypress`,
    // which has to be built and served (`legacy.html`).
    e2e: {
        // Not this directory's `vite.config.ts`, which builds the library.
        ...e2eConfig(vitePreprocessor({ configFile: false })),
        specPattern: "test/cypress/e2e/**/*.cy.{js,ts}",
        supportFile: "test/cypress/support/e2e.js",
        numTestsKeptInMemory: 5,
        defaultCommandTimeout: 30000,
    },
    component: {
        devServer: {
            framework: "react",
            bundler: "vite",
            viteConfig: {
                define: {
                    DOENETML_VERSION: JSON.stringify(doenetmlVersion),
                },
                resolve: {
                    alias: [
                        // Resolve `@doenet/codemirror` to its source rather
                        // than the built dist. The dist embeds the LSP IIFE
                        // (which itself contains a data-URL-inlined WASM) as
                        // a single string literal: when Rust builds the WASM
                        // unoptimized (e.g. CI without `wasm-opt`), that
                        // literal exceeds esbuild's parser limits and Vite's
                        // `vite:client-inject` transform fails with
                        // "Unterminated string literal". Consuming the source
                        // routes the `?raw` LSP import through the
                        // `raw-large-bundle` plugin below, which sidesteps
                        // the problem regardless of WASM size. Subpath
                        // imports (`/style.css`, `/*json`) still resolve via
                        // the package exports against the dist.
                        {
                            find: /^@doenet\/codemirror$/,
                            replacement: codemirrorSrc,
                        },
                    ],
                },
                plugins: [
                    {
                        // Large pre-built IIFE bundles imported via `?raw`
                        // (the LSP language server, the inlined doenetml worker)
                        // trigger a parse error in Vite's import-analysis on
                        // its multi-MB string literal. Intercept the load and
                        // return a base64-encoded string that decodes at
                        // runtime so es-module-lexer never sees the raw blob.
                        name: "raw-large-bundle",
                        enforce: "pre" as const,
                        load(id: string) {
                            if (
                                /[?&]raw\b/.test(id) &&
                                (id.includes("@doenet/lsp") ||
                                    id.includes("/packages/lsp/") ||
                                    id.includes("@doenet/doenetml-worker") ||
                                    id.includes("/packages/doenetml-worker/"))
                            ) {
                                const filePath = id.replace(/[?#].*$/, "");
                                const content = fs.readFileSync(
                                    filePath,
                                    "utf-8",
                                );
                                const b64 =
                                    Buffer.from(content).toString("base64");
                                // Decode base64 → bytes → UTF-8 at runtime.
                                // `atob` alone yields a Latin-1 string, which
                                // turns every multi-byte character in the
                                // bundle — the English message catalogs and
                                // the typography in them, among others — into
                                // mojibake before it reaches the Blob the
                                // worker is built from. The same
                                // plugin in ../doenetml-iframe/cypress.config.ts
                                // decodes its bundle this way; keep the two in
                                // step.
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
                    exclude: [
                        "@doenet/lsp",
                        "@doenet/doenetml-worker",
                        "@doenet/codemirror",
                    ],
                    // Give the dep scan a way into `@doenet/codemirror`
                    // (#1735). `exclude` above matches the bare specifier
                    // before the alias is applied, so the scanner externalizes
                    // `@doenet/codemirror` on sight and never crawls the
                    // source it actually resolves to — which leaves everything
                    // reachable only through the editor's CodeMirror stack
                    // undiscovered until a spec imports it for real. Vite then
                    // re-optimizes mid-run and reloads the page, killing the
                    // chunk request whichever spec was mounting is waiting on.
                    // Naming the source root as an entry crawls it up front
                    // instead.
                    //
                    // Cypress seeds `entries` with the spec files and the
                    // support file, and Vite concatenates arrays when merging
                    // the two configs, so this adds to that list rather than
                    // replacing it. Nothing else needs naming: the scanner
                    // does follow the `import()` in `EditorViewerLazy`, and
                    // `@doenet/codemirror` is the only excluded package
                    // aliased to source, so it is the only one whose graph the
                    // scan would otherwise miss.
                    entries: [codemirrorSrcEntry],
                    // A floor under the scan. Every name here is reachable
                    // from the entry above, so the list is belt-and-braces
                    // rather than the mechanism and should not need to grow:
                    // if something new goes undiscovered, add an entry that
                    // reaches it rather than a name here.
                    include: [
                        "@codemirror/state",
                        "@codemirror/view",
                        "@codemirror/language",
                        "@codemirror/lint",
                        "@codemirror/autocomplete",
                        // Reached from `selection-highlight.ts` (#1735).
                        "@codemirror/search",
                        "@uiw/react-codemirror",
                        "@lezer/highlight",
                        "@qualified/lsp-connection",
                        "@qualified/vscode-jsonrpc-ww",
                        // The LSP value imports — runtime constants
                        // (`CompletionItemKind`, `MarkupKind`) pulled in
                        // by `@doenet/lsp-tools/auto-completer/methods/*`
                        // and the client-side `vscode-languageserver-protocol/browser`
                        // imported directly by `@doenet/codemirror`'s
                        // `lsp/worker.ts`. Without these, Vite first
                        // discovers them while the contextHelp spec is
                        // loading and triggers a "optimized dependencies
                        // changed. reloading" that aborts the spec's
                        // dynamic import.
                        "vscode-languageserver/browser",
                        "vscode-languageserver-protocol/browser",
                    ],
                },
            },
        },
        specPattern: "test/cypress/component/**/*.cy.{js,jsx,ts,tsx}",
        supportFile: "test/cypress/support/component.ts",
        indexHtmlFile: "test/cypress/support/component-index.html",
        setupNodeEvents(on) {
            on("file:preprocessor", vitePreprocessor());
            on("task", {
                /**
                 * Print the app's console warnings and errors from a failing
                 * test into the runner's own output (#1719) — nothing the
                 * browser logs reaches the terminal under `cypress run`, so a
                 * boot-timing flake otherwise arrives on CI as a bare
                 * "expected to find content ... but never did".
                 *
                 * This is the printing half; the collecting half is
                 * `test/cypress/support/component.ts`, which calls this from a
                 * root `afterEach` and carries the reasoning.
                 */
                printAppConsole({
                    title,
                    attempt,
                    messages,
                    diagnosis,
                }: {
                    title: string;
                    attempt: number;
                    messages: string[];
                    diagnosis: string | null;
                }) {
                    console.log(
                        `\n--- app console during failing test (attempt ${attempt}): ${title}`,
                    );
                    // Above the transcript rather than inside it: when
                    // `component.ts` recognizes a failure shape, the reader
                    // should not have to find the line it recognized.
                    if (diagnosis) {
                        console.log(`    *** ${diagnosis}`);
                    }
                    if (messages.length === 0) {
                        // Said out loud rather than left as a missing block —
                        // see `component.ts`: silence is itself the answer to
                        // the question #1719 turns on.
                        console.log("    (the app logged nothing)");
                    }
                    for (const message of messages) {
                        console.log(`    ${message}`);
                    }
                    console.log("--- end app console\n");
                    return null;
                },
            });
        },
    },
});
