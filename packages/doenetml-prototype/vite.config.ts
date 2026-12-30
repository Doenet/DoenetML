import react from "@vitejs/plugin-react";
import { type Plugin, type PluginOption, defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import dts from "vite-plugin-dts";
import * as path from "node:path";
import * as fs from "node:fs/promises";
import ts from "typescript";
import { visualizer } from "rollup-plugin-visualizer";
import postcssConfig from "./postcss.config.js";
import { modernFonts } from "./standalone/modern-fonts";
import { version } from "./package.json";
import { createRequire } from "module";
import { createPackageJsonTransformer } from "../../scripts/transform-package-json";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
const require = createRequire(import.meta.url);

// These are the dependencies that will not be bundled into the library: a page
// has its own, and the published package's `peerDependencies` name them.
//
// `math-expressions` resolves to `@doenet/math`, which inlines the Rust core as
// ~2.3 MiB of base64. Bundling it here puts a private copy in this library and
// then in everything that bundles this library's `dist`. Externalized, the
// application bundle resolves it once.
//
// Every other `@doenet/*` package is private, so nobody could install it: the
// library holds them, `@doenet/doenetml-editor` and `@doenet/i18n` among them.
// A page must read one copy of the latter, or the catalogs its loaders install
// are not the ones the viewer reads: this package's `i18n.js`.
const EXTERNAL_DEPS = ["react", "react-dom", "math-expressions"];

// The range `math-expressions` is published with, not `package.json`'s
// `file:../math`. `packages/doenetml/vite.config.ts` says why the two differ.
const MATH_EXPRESSIONS_PUBLISHED_RANGE = "^3.0.0-alpha.2";

/** Whether an import is of one of `EXTERNAL_DEPS` or of a path in it: with
 * `react-dom/client` bundled, a page would run two React DOM renderers. */
function isExternal(id: string) {
    return EXTERNAL_DEPS.some((dep) => id === dep || id.startsWith(`${dep}/`));
}

// The private packages whose types the library's own name, directly or through
// one another. By name: a pattern would match `package.json`'s dependencies
// only. The build fails on one that is missing (`checkDeclarations`).
const BUNDLED_TYPES = [
    "@doenet/codemirror",
    "@doenet/doenetml-editor",
    "@doenet/doenetml-worker",
    "@doenet/doenetml-worker-javascript",
    "@doenet/doenetml-worker-rust",
    "@doenet/i18n",
    "@doenet/lsp-tools",
    "@doenet/parser",
    "@doenet/static-assets",
    "@doenet/utils",
    "@types/unist",
    "@codemirror/autocomplete",
    "@codemirror/state",
    "@codemirror/view",
    "@uiw/react-codemirror",
    "style-mod",
    "vscode-jsonrpc",
    "vscode-languageserver-protocol",
    "vscode-languageserver-types",
];

/** Fail the build on a declaration that imports a package the published one
 * doesn't bring: to whoever installs it, its types would be `any`. */
async function checkDeclarations(files: string[]) {
    const problems: string[] = [];
    for (const file of files) {
        const { importedFiles, typeReferenceDirectives } = ts.preProcessFile(
            await fs.readFile(file, "utf-8"),
        );
        for (const { fileName } of [
            ...importedFiles,
            ...typeReferenceDirectives,
        ]) {
            if (!isExternal(fileName)) {
                problems.push(`${file} imports ${fileName}`);
            }
        }
    }
    if (problems.length > 0) {
        throw new Error(
            `Types not in the package (BUNDLED_TYPES):\n${problems.join("\n")}`,
        );
    }
}

const editorDist = path.dirname(require.resolve("@doenet/doenetml-editor"));

/**
 * Put MathQuill's Symbola in `dist/fonts/`, not in `style.css`: a library build
 * inlines each font its stylesheet names (here one, `modernFonts`), and a page
 * would load it, a third of the stylesheet, whether or not it draws math input
 * (#4002).
 */
function fontsBesideStylesheetPlugin(): Plugin {
    return {
        name: "fonts-beside-stylesheet",
        apply: "build",
        // After Vite's own plugins have made `style.css`.
        enforce: "post",
        generateBundle(_options, bundle) {
            const stylesheet = bundle["style.css"];
            if (stylesheet?.type !== "asset") return;
            const fonts: string[] = [];
            const css = String(stylesheet.source).replace(
                /url\((["']?)data:font\/woff2;base64,([^)"']+)\1\)/g,
                (_match, _quote, data: string) => {
                    fonts.push(data);
                    return `url(${SYMBOLA_FILE})`;
                },
            );
            if (fonts.length !== 1) {
                this.error(
                    `style.css should hold one inlined font, Symbola, not ${fonts.length}`,
                );
            }
            stylesheet.source = css;
            this.emitFile({
                type: "asset",
                fileName: SYMBOLA_FILE,
                source: Buffer.from(fonts[0], "base64"),
            });
        },
    };
}
const SYMBOLA_FILE = "fonts/Symbola.woff2";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        react(),
        // Pre-create doenetml-worker/ before viteStaticCopy's closeBundle hook runs.
        // Node's fs.cp for a directory calls mkdirAsync(dest) WITHOUT {recursive:true},
        // so if the parent doesn't exist it races against sibling file copies that would
        // have created it. Running mkdir here (in writeBundle, before closeBundle) breaks
        // the race.
        {
            name: "pre-create-doenetml-worker-dir",
            apply: "build",
            async writeBundle(opts) {
                await fs.mkdir(
                    path.join(opts.dir ?? "dist", "doenetml-worker"),
                    { recursive: true },
                );
            },
        },
        viteStaticCopy({
            targets: [
                {
                    // The cells core's worker and WASM. Not the JavaScript
                    // core's, which `@doenet/doenetml-worker`'s own `dist/`
                    // holds: nothing here runs it.
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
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
                // The fonts `style.css` loads.
                {
                    src: path.join(editorDist, "fonts/files/*.woff2"),
                    dest: "fonts/files/",
                },
                // The page npm shows (`dist/` is what is published). This
                // package's own README is about its development.
                {
                    src: "README.npm.md",
                    dest: "./",
                    rename: "README.md",
                },
            ],
        }),
        dts({
            rollupTypes: true,
            // The `@doenet/*` packages stay package names in the
            // declarations, as in `packages/doenetml/vite.config.ts`: as
            // relative paths into this repository the rollup could not
            // resolve them (`dist/codemirror.d.ts`).
            pathsToAliases: false,
            // Those packages are private, so their types are written into this
            // package's declarations.
            bundledPackages: BUNDLED_TYPES,
            // Declarations are first written to `dist/src/`, so that the
            // entries `i18n` and `source-navigation` (`src/i18n-entry.ts`,
            // `src/source-navigation-entry.ts`) don't take the declarations of
            // `src/i18n.tsx` and `src/source-navigation.ts` for their own.
            entryRoot: ".",
            afterBuild: async () => {
                // `vscode-jsonrpc`'s types use a global of its own, which
                // rolling them up leaves out.
                await fs.appendFile(
                    "dist/codemirror.d.ts",
                    "\ndeclare type Thenable<T> = PromiseLike<T>;\n",
                );
                await checkDeclarations(
                    (await fs.readdir("dist"))
                        .filter((file) => file.endsWith(".d.ts"))
                        .map((file) => path.join("dist", file)),
                );
            },
        }),
        visualizer() as PluginOption,
        fontsBesideStylesheetPlugin(),
        suppressLogPlugin(),
    ],
    css: {
        postcss: { plugins: [...postcssConfig.plugins, modernFonts()] },
    },
    server: {
        host: "0.0.0.0",
        port: 8012,
    },
    define: {
        DOENETML_VERSION: JSON.stringify(version),
    },
    build: {
        minify: false,
        cssMinify: "esbuild",
        lib: {
            entry: {
                index: "./src/index.ts",
                "doenetml-inline-worker": "./src/index-inline-worker.ts",
                // The other entries `@doenet/doenetml` has, by its names, so
                // that this package can take its place (docs/switch-plan.md).
                "doenetml-external-worker": "./src/index-external-worker.ts",
                codemirror: "./src/codemirror.ts",
                i18n: "./src/i18n-entry.ts",
                "source-navigation": "./src/source-navigation-entry.ts",
            },
            formats: ["es"],
            cssFileName: "style",
        },
        rollupOptions: {
            external: isExternal,
            output: {
                globals: Object.fromEntries(
                    EXTERNAL_DEPS.map((dep) => [dep, dep]),
                ),
            },
        },
    },
});
