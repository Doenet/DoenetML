#!/usr/bin/env node
/**
 * Fail if a built bundle holds two copies of a module that keeps state the
 * viewer and the editor share. Run with `npm run check:state-instances`,
 * which first brings the bundles below up to date (no work when they are), so
 * that it can't pass on an old build.
 *
 * The two are drawn from separate packages, and each copy of such a module has
 * its own state: a second one compiles, and draws, and then the keyboard types
 * nowhere, or the editor's controls stay in English. `@doenet/i18n` also has
 * a check of its own (`npm run check:i18n-instances`).
 *
 * Copies are counted by a string that survives minifying, over all the chunks
 * of one bundle together, since two copies can sit in two chunks.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/**
 * Each module, and a string its source holds once. `legacyOnly` marks those
 * of the legacy viewer, on the JavaScript core: no other bundle may hold them.
 */
const MODULES = [
    {
        name: "the Redux store",
        source: "packages/doenetml-legacy/src/state/slices/main.ts",
        marker: "main/updateRendererSVs",
        legacyOnly: true,
    },
    {
        name: "the keyboard contexts",
        source: "packages/doenetml-legacy/src/doenetml.tsx",
        marker: "DoenetFocusedMathInputContext",
        legacyOnly: true,
    },
    {
        name: "global-config",
        source: "packages/doenetml/src/global-config.ts",
        // Also in the new viewer's own `global-config.ts`.
        marker: "https://doenet.org/doenetml-worker/index.js",
    },
    {
        name: "the editor's language contexts (utils/i18n)",
        source: "packages/doenetml-editor/src/utils/i18n.tsx",
        marker: "DoenetChromeI18nContext",
    },
    {
        name: "the locale loaders (@doenet/i18n)",
        source: "packages/i18n/src/load.ts",
        // `CATALOG_PATH_PATTERN`, which `check:i18n-instances` counts as well.
        marker: String.raw`/\/locales\/([^/]+)\/([^/]+)\.ftl$/`,
    },
    {
        name: "the MathJax queue (DynamicMath)",
        source: "packages/doenetml-editor/src/utils/DynamicMath.tsx",
        marker: "DynamicMath: MathJax typesetting failed",
    },
    {
        name: "better-react-mathjax",
        source: "node_modules/better-react-mathjax/esm/MathJax/MathJax.js",
        marker: "did you use the MathJax component outside of a MathJaxContext",
    },
    {
        name: "the language server client (@doenet/codemirror)",
        source: "packages/codemirror/src/extensions/lsp/worker.ts",
        marker: "Cannot request context help without",
    },
];

/** Each bundle: the scripts one page loads together. */
const BUNDLES = [
    {
        name: "doenetml-legacy",
        dir: "packages/doenetml-legacy/dist",
        legacy: true,
    },
    {
        name: "doenetml",
        dir: "packages/doenetml/dist",
        // The single-file variant is a bundle of its own.
        only: (file) => file !== "doenetml-inline-worker.js",
    },
    {
        name: "standalone",
        dir: "packages/standalone/dist",
        // The single-file variant is a bundle of its own.
        only: (file) => file !== "doenet-standalone-inline.js",
    },
    {
        name: "standalone (inline)",
        dir: "packages/standalone/dist",
        only: (file) => file === "doenet-standalone-inline.js",
    },
];

const problems = [];

for (const { name, source, marker } of MODULES) {
    const text = readFileSync(join(root, source), "utf-8");
    if (text.split(marker).length !== 2) {
        problems.push(
            `${source} should hold ${JSON.stringify(marker)} once: copies of ${name} are counted with it`,
        );
    }
}

for (const { name: bundle, dir, only = () => true, legacy } of BUNDLES) {
    const files = existsSync(join(root, dir))
        ? readdirSync(join(root, dir), { recursive: true }).filter(
              (file) =>
                  /\.[cm]?js$/.test(file) &&
                  // A worker is a realm of its own.
                  !file.startsWith("doenetml-worker/") &&
                  only(file),
          )
        : [];
    if (files.length === 0) {
        problems.push(
            `${bundle} is not built (npm run build:all-no-docs): nothing to count`,
        );
        continue;
    }
    const texts = files.map((file) => [
        file,
        readFileSync(join(root, dir, file), "utf-8"),
    ]);
    for (const { name, marker, legacyOnly } of MODULES) {
        const found = texts.flatMap(([file, text]) =>
            Array(text.split(marker).length - 1).fill(file),
        );
        const wanted = legacyOnly && !legacy ? 0 : 1;
        if (found.length !== wanted) {
            problems.push(
                `${bundle} holds ${found.length} copies of ${name}, not ${wanted}${found.length ? `: ${found.join(", ")}` : ""}`,
            );
        }
    }
}

if (problems.length > 0) {
    console.error(problems.map((problem) => `- ${problem}`).join("\n"));
    process.exit(1);
}
console.log(
    `One copy each of ${MODULES.length} stateful modules in ${BUNDLES.length} bundles.`,
);
