import path from "node:path";
import { defineConfig } from "vitest/config";

// Not `vite.config.ts`, which is the library build. The tests run the source
// in `src/`, so they point the resolver WASM locator at the repository's
// build of it, and the cells core's WASM locator at its build; the built
// package finds its own copies beside `dist/`, which
// `test/built-package.test.ts` checks in plain Node.
//
// Two projects: `cells`, the default core, runs every test; `javascript`
// runs the suites that grade through the default core again with
// `DOENET_HEADLESS_CORE=javascript`, the JavaScript core kept by option
// until it is retired. A test the cells core fails today is a known failure
// there (`test/knownFailures.ts`), citing its issue.
const ON_EITHER_CORE = [
    "test/check.test.ts",
    "test/cli.test.ts",
    "test/gradeState.test.ts",
    "test/setValue.test.ts",
];

export default defineConfig({
    test: {
        environment: "node",
        testTimeout: 120000,
        projects: [
            {
                extends: true,
                test: { name: "cells", include: ["test/**/*.test.ts"] },
            },
            {
                extends: true,
                test: {
                    name: "javascript",
                    include: ON_EITHER_CORE,
                    env: { DOENET_HEADLESS_CORE: "javascript" },
                },
            },
        ],
        env: {
            DOENET_HEADLESS_RESOLVER_WASM: path.resolve(
                import.meta.dirname,
                "../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
            ),
            DOENET_HEADLESS_CELLS_WASM: path.resolve(
                import.meta.dirname,
                "../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        },
    },
});
