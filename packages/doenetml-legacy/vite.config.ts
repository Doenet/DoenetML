import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import * as path from "node:path";
import { createRequire } from "module";
const require = createRequire(import.meta.url);
import dts from "vite-plugin-dts";
import { createPackageJsonTransformer } from "../../scripts/transform-package-json";
import { version } from "./package.json";
import {
    ignoreWireitCachesPlugin,
    prefigureDynamicImportIgnorePlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";

// These are the dependencies that will not be bundled into the library.
//
// `math-expressions` resolves to `@doenet/math`, which inlines the Rust core as
// ~2.3 MiB of base64. Bundling it here put a private copy in this library *and*
// in every sibling library, so `doenet-standalone.js` ended up carrying three
// copies of the same bytes. Externalized, the application bundle resolves it
// once.
const EXTERNAL_DEPS = ["react", "react-dom", "math-expressions"];

// `math-expressions` stays in that list, and that is what puts it into the
// published `dist/package.json`'s `peerDependencies`.
//
// The range is named here rather than taken from `package.json`, because the
// two want different strings. `package.json` says `file:../math`, which is what
// makes every `import me from "math-expressions"` in this package resolve to
// `@doenet/math` — the seam that inlines the WASM core, and the module every
// sibling workspace and the standalone app resolve too. Declaring the registry
// range there instead would make npm install the published package *inside*
// `packages/doenetml-legacy`, so this package alone would type-check and test against
// a different module than it ships.
//
// The dot in `-alpha.1` is load-bearing: without it npm semver reads the tail
// as one alphanumeric identifier and compares it as text, so `-alpha.10` would
// sort before `-alpha.9`. See the range table in
// `MATH_EXPRESSIONS_RUST_MIGRATION_PLAN.md`. When upstream reaches a real
// `3.0.0`, this becomes `^3.0.0`.
const MATH_EXPRESSIONS_PUBLISHED_RANGE = "^3.0.0-alpha.2";

// `@doenet/doenetml-editor` is private and bundled, so its types ship here too:
// its declarations are copied into this directory of `dist/`, and this
// package's own refer to them there instead of by a name nobody can install.
const EDITOR_TYPES_DIR = "editor-types";
const editorDist = path.dirname(require.resolve("@doenet/doenetml-editor"));

/** Point a declaration file's `@doenet/doenetml-editor` imports at the copy. */
function useCopiedEditorTypes(filePath: string, content: string) {
    // `dist`, or `build:dev`'s `dist-dev`.
    const [outDir] = path
        .relative(import.meta.dirname, filePath)
        .split(path.sep);
    const fromFile = path.relative(
        path.dirname(filePath),
        path.join(import.meta.dirname, outDir, EDITOR_TYPES_DIR),
    );
    const dir = fromFile.split(path.sep).join("/");
    const prefix = dir.startsWith(".") ? dir : `./${dir}`;
    return content.replace(
        /(["'])@doenet\/doenetml-editor(?:\/([\w-]+\.js))?\1/g,
        (_match, quote: string, entry = "index.js") =>
            `${quote}${prefix}/${entry}${quote}`,
    );
}

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => {
    // If we call vite build --mode="development", we want to deactivate `lib` mode so that html assets get built.
    // This is so we can copy them into our `demos` package for inclusion in the website.
    const devBuild = mode === "development";
    return {
        base: "./",
        plugins: [
            ignoreWireitCachesPlugin(),
            react(),
            dts({
                rollupTypes: false,
                // The `@doenet/*` packages stay package names in the
                // declarations. Turning tsconfig.build.json's path aliases
                // into relative paths gave paths into this repository
                // (`../packages/i18n/dist`, `../packages/utils/dist`, ...),
                // which don't exist from `dist/`, nor for anyone installing
                // the package: `dist/i18n.d.ts` then exported nothing.
                pathsToAliases: false,
                beforeWriteFile: (filePath, content) => ({
                    filePath,
                    content: useCopiedEditorTypes(filePath, content),
                }),
            }),
            viteStaticCopy({
                targets: [
                    {
                        // Copy everything from the same directory as `index.js`. This will include
                        // `index.js.map`
                        src: path.join(
                            require.resolve("@doenet/doenetml-worker/index.js"),
                            "../*",
                        ),
                        dest: "doenetml-worker/",
                    },
                    {
                        src: "package.json",
                        dest: "./",
                        transform: createPackageJsonTransformer({
                            externalDeps: EXTERNAL_DEPS,
                            publishRanges: {
                                "math-expressions":
                                    MATH_EXPRESSIONS_PUBLISHED_RANGE,
                            },
                        }),
                    },
                    // The fonts `style.css` loads, and the editor's types.
                    {
                        src: path.join(editorDist, "fonts/*"),
                        dest: "fonts/",
                    },
                    // Folder by folder, since a `**` pattern would flatten them.
                    ...["*.d.ts", "EditorViewer", "utils"].map((types) => ({
                        src: path.join(editorDist, types),
                        dest: EDITOR_TYPES_DIR,
                    })),
                    // Ship the README in the published package (`dist/` is
                    // the publish root) so npm displays it.
                    { src: "README.md", dest: "./" },
                ],
            }),
            prefigureDynamicImportIgnorePlugin(),
            suppressLogPlugin(),
        ],
        define: {
            DOENETML_VERSION: JSON.stringify(version),
        },
        server: {
            host: "0.0.0.0",
            port: 8012,
        },
        build: {
            minify: false,
            lib: !devBuild && {
                entry: {
                    index: "./src/index.ts",
                    "doenetml-inline-worker": "./src/doenetml-inline-worker.ts",
                    "doenetml-external-worker":
                        "./src/doenetml-external-worker.ts",
                    // Direct access to the CodeMirror component without
                    // routing the editor stack through the main entry — see
                    // src/codemirror.ts.
                    codemirror: "./src/codemirror.ts",
                    // This bundle's `@doenet/i18n`, for a library on the
                    // same page to share (src/i18n.ts).
                    i18n: "./src/i18n.ts",
                    // Click-to-navigate between the source and the
                    // rendering, for another viewer in the editor to
                    // do as `DocViewer` does
                    // (src/source-navigation.ts).
                    "source-navigation": "./src/source-navigation.ts",
                    // MathJax's output kept out of the tab order, for
                    // another viewer to do as `DoenetViewer`'s renderers do
                    // (src/mathjax-tab-order.ts).
                    "mathjax-tab-order": "./src/mathjax-tab-order.ts",
                },
                formats: ["es"],
                cssFileName: "style",
            },
            rollupOptions: devBuild
                ? undefined
                : {
                      // The subpath pattern alongside the bare names:
                      // the editor's `utils/mathWasm.ts` reaches
                      // `math-expressions/wasm-web/…` on the consumer path,
                      // and rollup resolves a dynamic import at build time
                      // unless told not to. An exact-match entry does not
                      // cover a subpath, and here the subpath resolves to the
                      // wrong thing: `@doenet/math`, which backs the specifier
                      // in this repository, exports it as a stub that throws
                      // (`src/wasm-web-stub.ts`), and baking that stub into
                      // the published bundle would leave a consumer with a
                      // fallback that cannot work. It is the consumer's own
                      // `math-expressions` that has to answer this specifier,
                      // so it has to leave this build untouched.
                      //
                      // Deliberately not added to EXTERNAL_DEPS: that list is
                      // also what becomes `peerDependencies`, and the subpath
                      // is not a package to depend on.
                      external: [...EXTERNAL_DEPS, /^math-expressions\//],
                      output: {
                          globals: Object.fromEntries(
                              EXTERNAL_DEPS.map((dep) => [dep, dep]),
                          ),
                      },
                      onwarn(warning, warn) {
                          // Ignore warnings about module level directives. I.e., literal strings like `"use strict";` included at the top of source code.
                          if (warning.code === "MODULE_LEVEL_DIRECTIVE") {
                              return;
                          }
                          warn(warning);
                      },
                  },
        },
    };
});
