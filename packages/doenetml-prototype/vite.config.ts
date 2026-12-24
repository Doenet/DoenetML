import react from "@vitejs/plugin-react";
import { PluginOption, defineConfig } from "vite";
import { viteStaticCopy, TransformOption } from "vite-plugin-static-copy";
import dts from "vite-plugin-dts";
import * as path from "node:path";
import * as fs from "node:fs/promises";
import { visualizer } from "rollup-plugin-visualizer";
import { version } from "./package.json";
import { createRequire } from "module";
import {
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
const require = createRequire(import.meta.url);

// These are the dependencies that will not be bundled into the library.
//
// `math-expressions` resolves to `@doenet/math`, which inlines the Rust core as
// ~2.3 MiB of base64. Bundling it here puts a private copy in this library and
// then in everything that bundles this library's `dist` — `test-viewer` and
// `test-cypress`. Externalized, the application bundle resolves it once.
// (`packages/doenetml/vite.config.ts` carries the same rule for the published
// side, where the sibling that ends up carrying the copies is
// `doenet-standalone.js`; standalone does not consume this package.)
//
// `@doenet/i18n` is external for its own reason: a page must hold one copy
// of it, or the catalogs its loaders install are not the ones the viewers
// read (`npm run check:i18n-instances`). Its consumer's bundle resolves the
// one `@doenet/doenetml` resolves.
//
// `@doenet/doenetml` is the legacy editor that `DoenetEditor`
// (`src/doenet-editor.tsx`) mounts around `DoenetML` (#3967). Bundling it
// would put a second copy of the editor, CodeMirror and the JavaScript
// core's viewer in this library; the host already has (or installs) it.
// Its subpaths (`@doenet/doenetml/style.css`, `.../codemirror.js`) are
// external too, see `isExternal`.
const EXTERNAL_DEPS = [
    "react",
    "react-dom",
    "math-expressions",
    "@doenet/i18n",
    "@doenet/doenetml",
];

// The packages whose subpaths are external as well as the package itself.
// Matched on a `/` after the name, so `@doenet/doenetml-worker` and
// `@doenet/doenetml-to-pretext`, which this library does bundle, are not.
const EXTERNAL_WITH_SUBPATHS = ["@doenet/doenetml"];

function isExternal(id: string) {
    return (
        EXTERNAL_DEPS.includes(id) ||
        EXTERNAL_WITH_SUBPATHS.some((dep) => id.startsWith(dep + "/"))
    );
}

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
                    // Copy everything from the same directory as `index.js`. This will include
                    // `index.js.map`
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/index.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                },
                {
                    // The cells core's worker and WASM, served beside the
                    // other worker (ADR 0020 in packages/cells-core).
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
                        "../*",
                    ),
                    dest: "doenetml-worker/",
                },
                {
                    src: "package.json",
                    dest: "./",
                    transform: transformPackageJson,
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
        }),
        visualizer() as PluginOption,
        suppressLogPlugin(),
    ],
    server: {
        host: "0.0.0.0",
        port: 8012,
    },
    define: {
        DOENETML_VERSION: JSON.stringify(version),
    },
    build: {
        minify: false,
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
                // A bare `@doenet/i18n` reached through a bundled package
                // (`@doenet/utils`' diagnostics, under the PreFigure
                // converter) is `@doenet/doenetml`'s copy, the one this
                // viewer reads, so a page holds one.
                paths: { "@doenet/i18n": "@doenet/doenetml/i18n.js" },
            },
        },
    },
});

/**
 * Trim and modify the `package.json` file so that it is suitable for publishing.
 */
function transformPackageJson(contents: string, filePath: string) {
    const pkg = JSON.parse(contents);
    const allDeps = {
        ...pkg.dependencies,
        ...pkg.peerDependencies,
        ...pkg.devDependencies,
    };
    // Delete unneeded entries
    delete pkg.private;
    delete pkg.scripts;
    delete pkg.devDependencies;
    delete pkg.peerDependencies;
    delete pkg.dependencies;
    delete pkg.prettier;
    delete pkg.wireit;

    // Everything that is externalized should be a peer dependency
    pkg.devDependencies = {};
    for (const dep of EXTERNAL_DEPS) {
        if (!allDeps[dep]) {
            console.warn(
                dep,
                "is listed as a dependency for vite to externalize, but a version is not specified in package.json.",
            );
            continue;
        }
        pkg.devDependencies[dep] = allDeps[dep];
    }

    // Fix up the paths. The existing package.json refers to files in the `./dist` directory. But
    // the new package.json will be in the ./dist directory itself, so we need to remove any `./dist`
    // prefix from the paths.
    const outputPackageJsonPath = path.join(
        path.dirname(filePath),
        "./dist/package.json",
    );
    if (Array.isArray(pkg.files)) {
        pkg.files = pkg.files.map((file: string) =>
            getPathRelativeToPackageJson(file, outputPackageJsonPath),
        );
    }
    for (const exp of Object.values(pkg.exports ?? {}) as Record<
        string,
        string
    >[]) {
        for (const [format, path] of Object.entries(exp)) {
            exp[format] = getPathRelativeToPackageJson(
                path,
                outputPackageJsonPath,
            );
        }
    }

    return JSON.stringify(pkg, null, 4);
}

function getPathRelativeToPackageJson(
    relPath: string,
    packageJsonPath: string,
) {
    const packageJsonDir = path.dirname(packageJsonPath);
    return "./" + path.relative(packageJsonDir, path.join(__dirname, relPath));
}
