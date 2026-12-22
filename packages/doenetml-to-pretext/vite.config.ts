//import { PluginOption, defineConfig } from "vite";
import { defineConfig } from "vitest/config";
import dts from "vite-plugin-dts";
import { version } from "./package.json";
import {
    cellsWasmNotInlinedPlugin,
    ignoreWireitCachesPlugin,
} from "../../scripts/vite-plugins";

// These are the dependencies that will not be bundled into the library.
const EXTERNAL_DEPS = ["react", "react-dom"];

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => {
    // If we call vite build --mode="development", we want to deactivate `lib` mode so that html assets get built.
    // This is so we can copy them into our `demos` package for inclusion in the website.
    const devBuild = mode === "development";
    return {
        base: "./",
        plugins: [
            ignoreWireitCachesPlugin(),
            // The cells glue's own default URL for its WASM would inline it
            // a second time; `src/cells-core.ts` always hands it the bytes.
            cellsWasmNotInlinedPlugin(),
            dts({ rollupTypes: true }),
        ],
        worker: {
            format: "es",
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
            lib: !devBuild && {
                entry: {
                    index: "./src/index.ts",
                    "pretext-xml": "./src/pretext-xml.ts",
                },
                formats: ["es"],
                cssFileName: "style",
            },
            rollupOptions: devBuild
                ? undefined
                : {
                      external: EXTERNAL_DEPS,
                      output: {
                          globals: Object.fromEntries(
                              EXTERNAL_DEPS.map((dep) => [dep, dep]),
                          ),
                      },
                  },
        },
        test: {
            setupFiles: ["@vitest/web-worker"],
            // Every test here boots a DoenetML core in a worker and waits for a
            // document to settle; the whole file takes ~50 s for ~50 tests, so
            // each one is about 800 ms against vitest's 5 s default. Every
            // sibling package that drives the core already sets a generous
            // timeout (`doenetml-worker*` 180 s, `doenetml-print` 300 s,
            // `@doenet/math` 60 s); this one was left on the default.
            //
            // Raising it was *not* what fixed the flake this comment used to
            // blame on runner load. The last test in `pretext-export.test.ts`
            // timed out at 5,002 ms in
            // https://github.com/Doenet/DoenetML/actions/runs/31812092145 and
            // then again, after the raise, at 60,031 ms in
            // https://github.com/Doenet/DoenetML/actions/runs/31821055854 —
            // both times on the same test, which takes 684 ms locally. A number
            // that moves with the limit is not a slow test; it is a hang.
            //
            // The hang was the file leaking one core worker per conversion
            // until the browser ran the runner out of memory; the fix is
            // `DoenetMLToPretext.dispose`, see `test/utils/run-through-core.ts`
            // for the measurements. This stays generous so a genuinely slow
            // document is not misreported as a hang, and because a wedged
            // session still costs the round-trip budget plus one retry.
            testTimeout: 60000,
            // Two projects: `cells`, the export's default core, runs every
            // file; `javascript` runs the export's own tests again on the
            // JavaScript core (`DOENET_PRETEXT_TEST_CORE`), kept by option
            // until it is retired. A test the cells core fails today is a
            // known failure there (`test/knownFailures.ts`), citing its
            // issue.
            projects: [
                { extends: true, test: { name: "cells" } },
                {
                    extends: true,
                    test: {
                        name: "javascript",
                        include: ["test/pretext-export.test.ts"],
                        env: { DOENET_PRETEXT_TEST_CORE: "javascript" },
                    },
                },
            ],
        },
    };
});
