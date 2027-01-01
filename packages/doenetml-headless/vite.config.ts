import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { viteStaticCopy } from "vite-plugin-static-copy";
import { checkDeclarations } from "../../scripts/check-declarations";
import { noJsCorePlugin } from "../../scripts/published-build-guard";
import { createPackageJsonTransformer } from "../../scripts/transform-package-json";
import {
    cellsWasmNotInlinedPlugin,
    ignoreWireitCachesPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";

// Left as bare imports and declared as peer dependencies, as in
// `packages/doenetml-legacy/vite.config.ts`: `math-expressions` is the math engine
// (inside this repository the `@doenet/math` seam; for a consumer the
// published package), and a host that also runs `@doenet/doenetml` resolves
// one copy of it.
const EXTERNAL_DEPS = ["math-expressions"];

// The published range, named here for the reason given beside
// `MATH_EXPRESSIONS_PUBLISHED_RANGE` in `packages/doenetml-legacy/vite.config.ts`
// (`package.json` says `file:../math`, which is what makes the specifier
// resolve to the seam in this repository). Keep the two in step.
const MATH_EXPRESSIONS_PUBLISHED_RANGE = "^3.0.0-alpha.2";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        suppressLogPlugin(),
        noJsCorePlugin(),
        // The core's WASM is shipped as a file beside the code
        // (the copy below), and always handed to the glue by
        // `src/cellsWasm.ts`, so the glue's own default URL goes.
        cellsWasmNotInlinedPlugin(),
        // The public types (`HeadlessCore`, `HeadlessSavedState`, ...) are
        // declared in `@doenet/utils`, which names types of the other two.
        // They are bundled into the code and are no dependencies of the
        // published package, so their declarations are inlined into
        // `index.d.ts` too.
        dts({
            rollupTypes: true,
            pathsToAliases: false,
            bundledPackages: [
                "@doenet/utils",
                "@doenet/i18n",
                "@doenet/parser",
                "@types/unist",
            ],
            afterBuild: () =>
                checkDeclarations("dist", (id) => EXTERNAL_DEPS.includes(id)),
        }),
        viteStaticCopy({
            targets: [
                {
                    // The cells core's WASM, beside the code that reads it
                    // (`src/cellsWasm.ts`): a file read from disk in Node,
                    // rather than MBs of base64 in the bundle.
                    src: "../cells-core/pkg/cells_wasm_bg.wasm",
                    dest: "./",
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
                { src: "README.md", dest: "./" },
            ],
        }),
    ],
    define: {
        // As in the worker builds: the message catalogs stay out of the
        // bundle; the core computes its prose in English unless given others.
        __DOENET_CODE_SPLIT_CATALOGS__: "false",
    },
    build: {
        minify: false,
        sourcemap: true,
        target: "node20",
        lib: {
            entry: {
                index: "./src/index.ts",
                cli: "./src/cli.ts",
            },
            formats: ["es"],
        },
        rollupOptions: {
            external: [...EXTERNAL_DEPS, /^math-expressions\//, /^node:/],
        },
    },
});
